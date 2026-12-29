use crate::{job::Job, model::*};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    net::TcpListener,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
struct Request {
    project: Project,
    dir: PathBuf,
    engine: String,
    node: PathBuf,
    git: Option<PathBuf>,
    hash: String,
    consent: Option<crate::retrieve::Offer>,
}
fn snapshot(req: &Request, g: &Path) -> Result<PathBuf> {
    if !valid_hash(&req.hash) {
        return Err("badRevision".into());
    }
    let prefix = git(&req.project, g)
        .args(["rev-parse", "--show-prefix"])
        .output()?;
    if !prefix.status.success() {
        return Err("noHistory".into());
    }
    let path = String::from_utf8(prefix.stdout)?;
    let rev = format!(
        "{}:{}",
        req.hash,
        path.trim_end_matches(['\r', '\n']).trim_end_matches('/')
    );
    crate::retrieve::ensure(
        &req.project,
        g,
        &req.dir,
        &req.hash,
        &rev,
        req.consent.as_ref(),
    )?;
    let root = req.dir.join("revision");
    fs::create_dir(&root)?;
    // No clone, checkout, worktree registration or persistent archive.
    if !path.trim().is_empty() {
        // git archive also applies the current subdirectory as a path filter.
        // Use the repository root with the already selected tree object.
        let top = git(&req.project, g)
            .args(["rev-parse", "--show-toplevel"])
            .output()?;
        if !top.status.success() {
            return Err("noHistory".into());
        }
        return extract_tree(
            req,
            g,
            &rev,
            &root,
            Path::new(String::from_utf8(top.stdout)?.trim_end()),
        );
    }
    extract_tree(req, g, &rev, &root, &req.project.root)
}
fn extract_tree(req: &Request, g: &Path, rev: &str, root: &Path, top: &Path) -> Result<PathBuf> {
    let mut child = git(&req.project, g)
        .arg("-C")
        .arg(top)
        .args(["archive", "--format=tar", rev])
        .stdout(Stdio::piped())
        .spawn()?;
    let mut archive = tar::Archive::new(child.stdout.take().unwrap());
    for e in archive.entries()? {
        let mut e = e?;
        let kind = e.header().entry_type();
        if !(kind.is_dir() || kind.is_file()) {
            return Err("links".into());
        }
        if !e.unpack_in(root)? {
            return Err("badRevision".into());
        }
    }
    drop(archive);
    if !child.wait()?.success() {
        return Err("badRevision".into());
    }
    Ok(root.to_owned())
}
fn phase(req: &Request, value: &str) -> Result<()> {
    fs::write(req.dir.join("phase"), value)?;
    Ok(())
}
fn worker(req: &Request) -> Result<()> {
    let p = &req.project;
    let modules = p.root.join("node_modules");
    let mut engine = req.engine.as_str();
    let root = if let Some(g) = req.git.as_deref() {
        phase(req, "extract")?;
        let temp = snapshot(req, g)?;
        engine = Project::engine_at(&temp);
        if engine == "Vite" {
            if !modules.is_dir() {
                return Err("deps".into());
            }
            junction::create(&modules, req.dir.join("node_modules"))?;
            for lock in [
                "bun.lock",
                "bun.lockb",
                "package-lock.json",
                "pnpm-lock.yaml",
                "yarn.lock",
            ] {
                if fs::read(p.root.join(lock)).ok() != fs::read(temp.join(lock)).ok() {
                    fs::write(req.dir.join("warning"), "lock")?;
                    break;
                }
            }
        }
        temp
    } else {
        p.root.clone()
    };
    let run = || {
        let mut cmd = Command::new(&req.node);
        cmd.current_dir(&root)
            .creation_flags(HIDDEN)
            .env("BROWSER", "none")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null());
        cmd
    };
    if engine == "Vite" {
        if !modules.join("vite/dist/node/index.js").is_file() {
            return Err("deps".into());
        }
        // Generated delivery variants are ignored by Git. Recreate them in
        // a historical view without touching the live project's sources.
        let pkg: Value = serde_json::from_slice(&fs::read(root.join("package.json"))?)?;
        let pre = pkg["scripts"]["predev"].as_str().unwrap_or_default();
        for (script, output) in [
            (
                "scripts/generate-payload-options.mjs",
                "src/content/payload-options.generated.ts",
            ),
            (
                "scripts/generate-delivery-media.mjs",
                "public/media/delivery",
            ),
        ] {
            if pre.contains(script) && root.join(script).is_file() && !root.join(output).exists() {
                phase(req, "media")?;
                if !run()
                    .arg("-e")
                    .arg(include_str!("generate.cjs"))
                    .arg(script)
                    .arg(&p.root)
                    .status()?
                    .success()
                {
                    return Err("generate".into());
                }
            }
        }
    }
    if engine == "HTML"
        && p.path.split(['?', '#']).next() == Some("/")
        && !root.join("index.html").is_file()
    {
        return Err("noEntry".into());
    }
    phase(req, "compile")?;
    let status = run()
        .arg("-e")
        .arg(include_str!("server.cjs"))
        .arg(engine)
        .arg(&req.dir)
        .arg(p.port.to_string())
        .arg(&modules)
        .arg(&p.path)
        .status()?;
    if !status.success() {
        if req.dir.join("http-failure").is_file() {
            return Err("httpFailed".into());
        }
        return Err("serverFailed".into());
    }
    Ok(())
}
pub fn child() -> Result<()> {
    let req: Request = serde_json::from_reader(std::io::stdin().lock())?;
    if let Err(e) = worker(&req) {
        let _ = fs::write(req.dir.join("failure"), e.to_string());
        return Err(e);
    }
    Ok(())
}
fn clean(dir: &Path) {
    if dir.parent() != Some(home().join("sessions").as_path())
        || !dir.join("webdeck.session").is_file()
    {
        return;
    }
    let link = dir.join("node_modules");
    if fs::symlink_metadata(&link).is_ok() && junction::delete(&link).is_err() {
        return;
    }
    for _ in 0..6 {
        if fs::remove_dir_all(dir).is_ok() || !dir.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}
pub fn clean_stale() {
    if let Ok(entries) = fs::read_dir(home().join("sessions")) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                clean(&entry.path())
            }
        }
    }
}
pub struct Session {
    job: Job,
    process: Child,
    dir: PathBuf,
    started: Instant,
    pub port: u16,
    pub hash: String,
    pub state: String,
    pub warning: bool,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.job.terminate();
        let _ = self.process.wait();
        clean(&self.dir)
    }
}
impl Session {
    pub fn directory(&self) -> &Path {
        &self.dir
    }
    pub fn offer(&self) -> Option<crate::retrieve::Offer> {
        serde_json::from_slice(&fs::read(self.dir.join("offer.json")).ok()?).ok()
    }
    pub fn start(config: &Config, id: u64, hash: &str) -> Result<Self> {
        Self::prepare(config, id, hash, None)
    }
    pub fn prepare(
        config: &Config,
        id: u64,
        hash: &str,
        consent: Option<crate::retrieve::Offer>,
    ) -> Result<Self> {
        let p = config.get(id)?.clone();
        p.check()?;
        if !hash.is_empty() && !valid_hash(hash) {
            return Err("badRevision".into());
        }
        let node = tool("node", &config.node)?;
        let git = if hash.is_empty() {
            None
        } else {
            Some(tool("git", &config.git)?)
        };
        let engine = p.engine().to_owned();
        if hash.is_empty()
            && engine == "Vite"
            && !p
                .root
                .join("node_modules/vite/dist/node/index.js")
                .is_file()
        {
            return Err("deps".into());
        }
        let listener = TcpListener::bind(("127.0.0.1", p.port))
            .or_else(|_| TcpListener::bind(("127.0.0.1", 0)))?;
        let port = listener.local_addr()?.port();
        let mut project = p;
        project.port = port;
        let dir = home().join("sessions").join(format!(
            "{id}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("webdeck.session"), b"1")?;
        let req = Request {
            project,
            dir: dir.clone(),
            node,
            git,
            engine,
            hash: hash.to_owned(),
            consent,
        };
        let log = fs::File::create(dir.join("server.log"))?;
        let job = Job::new()?;
        let mut process = Command::new(std::env::current_exe()?)
            .arg("--worker")
            .creation_flags(HIDDEN)
            .stdin(Stdio::piped())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        // The helper blocks on stdin until it is in our kill-on-close job.
        if let Err(e) = job.add(&process) {
            let _ = process.kill();
            let _ = process.wait();
            clean(&dir);
            return Err(e);
        }
        let s = Self {
            job,
            dir,
            hash: hash.to_owned(),
            port,
            started: Instant::now(),
            process,
            state: "prepare".into(),
            warning: false,
        };
        drop(listener);
        let mut s = s;
        let mut pipe = s.process.stdin.take().unwrap();
        pipe.write_all(&serde_json::to_vec(&req)?)?;
        Ok(s)
    }
    pub fn log(&self) -> String {
        let mut buf = Vec::new();
        if let Ok(mut f) = fs::File::open(self.dir.join("server.log")) {
            let _ = f.seek(SeekFrom::End(-5600));
            let _ = f.take(6000).read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).to_string()
    }
    pub fn status(&self, id: u64) -> Value {
        json!({"type":"state","id":id,"status":self.state,"port":self.port,"hash":self.hash,"warning":self.warning})
    }
    pub fn tick(&mut self) -> Result<bool> {
        if self.process.try_wait()?.is_some() {
            return Err(fs::read_to_string(self.dir.join("failure"))
                .unwrap_or_else(|_| "serverFailed".into())
                .into());
        }
        if matches!(self.state.as_str(), "running" | "paused") {
            return Ok(false);
        }
        if self.started.elapsed() > Duration::from_secs(240) {
            return Err("timeout".into());
        }
        let phase = if self.dir.join("ready").is_file() {
            "running".to_string()
        } else {
            fs::read_to_string(self.dir.join("phase")).unwrap_or_default()
        };
        if !phase.is_empty() && phase != self.state {
            self.state = phase;
            self.warning = self.dir.join("warning").exists();
            return Ok(true);
        }
        Ok(false)
    }
    pub fn pause(&mut self) -> Result<()> {
        if self.state == "running" {
            self.job.pause()?;
            self.state = "paused".into()
        }
        Ok(())
    }
    pub fn resume(&mut self) {
        if self.state == "paused" {
            self.job.resume();
            self.state = "running".into()
        }
    }
}
