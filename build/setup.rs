//! Windows x64 bootstrapper for Jirka Store. The same MSI is also available
//! separately for deployment. No script, download or elevation helper is used.
#![windows_subsystem = "windows"]
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};
const MSI: &[u8] = include_bytes!(env!("WEBDECK_MSI"));

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

fn message(cs: &str, en: &str, flags: u32) -> i32 {
    let czech = unsafe { GetUserDefaultUILanguage() } & 0x3ff == 5;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    unsafe {
        MessageBoxW(
            0,
            wide(if czech { cs } else { en }).as_ptr(),
            wide("WebDeck").as_ptr(),
            flags,
        )
    }
}
fn write_msi(path: &Path) -> io::Result<()> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(MSI)?;
    f.sync_all()?;
    drop(f);
    if fs::read(path)? != MSI {
        return Err(io::Error::other("MSI"));
    }
    Ok(())
}
fn install(quiet: bool) -> io::Result<()> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = env::temp_dir().join(format!("WebDeck-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("WebDeck.msi");
    let result = write_msi(&path).and_then(|_| {
        let win = env::var_os("SystemRoot").ok_or_else(|| io::Error::other("Windows"))?;
        Command::new(Path::new(&win).join("System32/msiexec.exe"))
            .arg("/i")
            .arg(&path)
            .arg(if quiet { "/qn" } else { "/passive" })
            .arg("/norestart")
            .status()
    });
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(&dir);
    match result?.code() {
        Some(0) if !quiet => {
            let local = env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("Windows"))?;
            Command::new(Path::new(&local).join("Programs/WebDeck/WebDeck.exe")).spawn()?;
        }
        Some(0 | 3010) => {}
        _ => return Err(io::Error::other("MSI")),
    }
    Ok(())
}
fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let quiet = args.first().is_some_and(|s| s == "--quiet");
    let result = match &args[..] {
        [cmd, dest] if cmd == "--extract" => {
            return if write_msi(Path::new(dest)).is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        [] => {
            if message(
                "Nainstalovat WebDeck pro tento účet a otevřít knihovnu projektů?",
                "Install WebDeck for this account and open the project library?",
                0x24,
            ) != 6
            {
                return ExitCode::SUCCESS;
            }
            install(false)
        }
        [_] if quiet => install(true),
        _ => return ExitCode::FAILURE,
    };
    if result.is_err() {
        if !quiet {
            message(
                "Instalaci se nepodařilo dokončit. Zavři WebDeck a spusť samostatné MSI z GitHubu.",
                "Setup could not finish. Close WebDeck and run the standalone MSI from GitHub.",
                0x10,
            );
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
