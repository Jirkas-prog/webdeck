use crate::model::Result;
use std::{mem::size_of, os::windows::io::AsRawHandle, process::Child};
use windows::Win32::{
    Foundation::{CloseHandle, BOOL, HANDLE},
    System::{Diagnostics::ToolHelp::*, JobObjects::*, Threading::*},
};
struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
struct Frozen(Owned);
impl Drop for Frozen {
    fn drop(&mut self) {
        unsafe {
            ResumeThread(self.0 .0);
        }
    }
}
pub struct Job {
    handle: Owned,
    paused: Vec<Frozen>,
}
impl Job {
    pub fn new() -> Result<Self> {
        unsafe {
            let handle = Owned(CreateJobObjectW(None, None)?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                handle.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )?;
            Ok(Self {
                handle,
                paused: vec![],
            })
        }
    }
    pub fn add(&self, c: &Child) -> Result<()> {
        unsafe { AssignProcessToJobObject(self.handle.0, HANDLE(c.as_raw_handle()))? }
        Ok(())
    }
    pub fn terminate(&self) {
        unsafe {
            let _ = TerminateJobObject(self.handle.0, 0);
            // The worker can exit a little before Node and its helpers. Wait
            // for our job to drain before another revision reuses the port.
            for _ in 0..80 {
                let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
                if QueryInformationJobObject(
                    self.handle.0,
                    JobObjectBasicAccountingInformation,
                    (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    None,
                )
                .is_err()
                    || info.ActiveProcesses == 0
                {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }
    pub fn resume(&mut self) {
        self.paused.clear()
    }
    pub fn pause(&mut self) -> Result<()> {
        if !self.paused.is_empty() {
            return Ok(());
        }
        // Retain a handle for every successful suspend. A failed operation
        // unwinds this local vector and restores the previous suspend counts.
        let mut held = Vec::new();
        unsafe {
            let mut ids = [0usize; 513];
            QueryInformationJobObject(
                self.handle.0,
                JobObjectBasicProcessIdList,
                ids.as_mut_ptr().cast(),
                size_of::<[usize; 513]>() as u32,
                None,
            )?;
            let n = (ids[0] >> 32).min(512);
            let members = &ids[1..=n];
            let snapshot = Owned(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)?);
            let mut entry = THREADENTRY32 {
                dwSize: size_of::<THREADENTRY32>() as u32,
                ..Default::default()
            };
            Thread32First(snapshot.0, &mut entry)?;
            loop {
                let pid = entry.th32OwnerProcessID;
                if members.contains(&(pid as usize)) {
                    if let Ok(t) = OpenThread(
                        THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
                        false,
                        entry.th32ThreadID,
                    ) {
                        let thread = Owned(t);
                        if GetProcessIdOfThread(t) == pid {
                            let proc =
                                Owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?);
                            let mut ours = BOOL(0);
                            IsProcessInJob(proc.0, self.handle.0, &mut ours)?;
                            if ours.as_bool() && SuspendThread(t) != u32::MAX {
                                held.push(Frozen(thread))
                            }
                        }
                    }
                }
                if Thread32Next(snapshot.0, &mut entry).is_err() {
                    break;
                }
            }
        }
        if held.is_empty() {
            return Err("pauseFailed".into());
        }
        self.paused = held;
        Ok(())
    }
}
