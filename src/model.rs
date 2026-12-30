use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
pub const HIDDEN: u32 = 0x08000000;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub root: PathBuf,
    pub port: u16,
    pub path: String,
}
impl Project {
    pub fn engine(&self) -> &'static str {
        Self::engine_at(&self.root)
    }
    pub fn engine_at(root: &Path) -> &'static str {
        let manifest = fs::read(root.join("package.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        if manifest.is_some_and(|p| {
            p["devDependencies"]["vite"].is_string()
                || p["dependencies"]["vite"].is_string()
                || p["scripts"]["dev"]
                    .as_str()
                    .is_some_and(|s| s.split_whitespace().any(|a| a == "vite"))
        }) || ["ts", "js", "mts", "mjs", "cts", "cjs"]
            .iter()
            .any(|ext| root.join(format!("vite.config.{ext}")).is_file())
        {
            "Vite"
        } else {
            "HTML"
        }
    }
    pub fn check(&self) -> Result<()> {
        if !self.root.is_absolute() || !self.root.is_dir() {
            return Err("folderMissing".into());
        }
        if self.port < 1024
            || self.name.trim().is_empty()
            || self.name.len() > 160
            || !self.path.starts_with('/')
            || self.path.starts_with("//")
            || self.path.contains(['\\', '\n', '\r'])
        {
            return Err("invalid".into());
        }
        Ok(())
    }
    pub fn info(&self) -> Value {
        let mut v = json!(self);
        v["engine"] = json!(self.engine());
        v["exists"] = json!(self.root.is_dir());
        v
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    #[default]
    #[serde(other)]
    System,
}
impl Theme {
    pub fn dark(self, system_dark: bool) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => system_dark,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub lang: String,
    pub theme: Theme,
    pub projects: Vec<Project>,
    pub git: String,
    pub node: String,
    pub favorites: std::collections::BTreeMap<u64, std::collections::BTreeSet<String>>,
}
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA")).join("WebDeck")
}
impl Config {
    pub fn load() -> Result<Self> {
        Self::load_from(&home())
    }
    fn load_from(dir: &Path) -> Result<Self> {
        let file = dir.join("projects.json");
        let mut c: Config = crate::storage::load(&file, |cfg: &Self| {
            let mut ids = std::collections::BTreeSet::new();
            cfg.projects
                .iter()
                .all(|p| p.id != 0 && ids.insert(p.id) && p.root.is_absolute())
        })?
        .unwrap_or_default();
        if c.lang != "en" {
            c.lang = "cs".into()
        }
        Ok(c)
    }
    pub fn persist(&self) -> Result<()> {
        crate::storage::save(&home().join("projects.json"), self)?;
        Ok(())
    }
    pub fn get(&self, id: u64) -> Result<&Project> {
        self.projects
            .iter()
            .find(|p| p.id == id)
            .ok_or("missing".into())
    }
    pub fn save_project(&mut self, mut p: Project) -> Result<u64> {
        p.name = p.name.trim().to_owned();
        p.check()?;
        let root = fs::canonicalize(&p.root)?;
        if self
            .projects
            .iter()
            .any(|q| q.id != p.id && fs::canonicalize(&q.root).ok().as_ref() == Some(&root))
        {
            return Err("duplicate".into());
        }
        if p.id == 0 {
            p.id = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis() as u64;
            while self.get(p.id).is_ok() {
                p.id += 1
            }
        } else if self.get(p.id)?.root != p.root {
            self.favorites.remove(&p.id);
        }
        let id = p.id;
        if let Some(old) = self.projects.iter_mut().find(|q| q.id == id) {
            *old = p
        } else {
            self.projects.push(p)
        }
        Ok(id)
    }
    pub fn set_favorite(&mut self, id: u64, hash: &str, enabled: bool) -> Result<()> {
        self.get(id)?;
        if !valid_hash(hash) {
            return Err("badRevision".into());
        }
        let favorites = self.favorites.entry(id).or_default();
        if enabled {
            favorites.insert(hash.to_owned());
        } else {
            favorites.remove(hash);
        }
        if favorites.is_empty() {
            self.favorites.remove(&id);
        }
        Ok(())
    }
    pub fn state(&self) -> Value {
        json!({"type":"config","lang":self.lang,"theme":self.theme,"node":self.node,"git":self.git,"favorites":self.favorites,"projects":self.projects.iter().map(Project::info).collect::<Vec<_>>()})
    }
}
pub fn tool(name: &str, chosen: &str) -> Result<PathBuf> {
    let file = format!("{name}.exe");
    if !chosen.is_empty() {
        let p = PathBuf::from(chosen);
        if p.is_absolute() && p.is_file() {
            return Ok(p);
        }
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut list = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect::<Vec<_>>();
    list.push(PathBuf::from(r"C:\Program Files\nodejs"));
    list.push(PathBuf::from(r"C:\Program Files\Git\cmd"));
    for d in list {
        let p = d.join(&file);
        if p.is_file() {
            return Ok(p);
        }
    }
    Err(format!("need-{name}").into())
}
pub fn git(p: &Project, exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    let mut dir = p.root.as_path();
    while !dir.join(".git").exists() {
        if let Some(parent) = dir.parent() {
            dir = parent
        } else {
            break;
        }
    }
    // A selected checkout can live on a drive from another Windows account.
    // Scope ownership recognition to this invocation and this one trusted path.
    if dir.join(".git").exists() {
        cmd.args([
            "-c",
            &format!(
                "safe.directory={}",
                dir.to_string_lossy().replace('\\', "/")
            ),
        ]);
    }
    cmd.creation_flags(HIDDEN)
        // A partial clone may otherwise contact its remote even for a read.
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(["-c", "core.fsmonitor=false", "--no-pager", "-C"])
        .arg(&p.root);
    cmd
}
pub fn history(p: &Project, git_path: &str) -> Result<Value> {
    let g = tool("git", git_path)?;
    let call = |args: &[&str]| -> Result<String> {
        let out = git(p, &g).args(args).output()?;
        if !out.status.success() {
            return Err("noHistory".into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
    };
    let branch = call(&["rev-parse", "--abbrev-ref", "HEAD"])?;
    let head = call(&["rev-parse", "--verify", "HEAD"])?;
    let raw_refs = call(&[
        "for-each-ref",
        "--format=%(objectname)%09%(objecttype)%09%(*objectname)%09%(*objecttype)%09%(refname)%09%(symref)",
        "refs/heads", "refs/remotes", "refs/tags",
    ])?;
    let refs = raw_refs.lines().filter_map(parse_ref).collect::<Vec<_>>();
    // Keep the real parents, even when the selected website is a subdirectory.
    // Restricting the log to a path can silently rewrite merge ancestry.
    let log = call(&[
        "log",
        "--date-order",
        "--no-show-signature",
        "--format=%H%x09%T%x09%P%x09%at%x09%an%x09%s",
        "HEAD",
        "--branches",
        "--remotes",
        "--tags",
        "--",
    ])?;
    let mut commits = Vec::new();
    for line in log.lines() {
        let fields = line.splitn(6, '\t').collect::<Vec<_>>();
        if let [hash, tree, parents, time, author, msg] = fields.as_slice() {
            let parents = parents
                .split_whitespace()
                .filter(|s| valid_hash(s))
                .collect::<Vec<_>>();
            commits
                .push(json!({"hash":hash,"tree":tree,"parents":parents,"time":time,"author":author,"msg":msg}));
        }
    }
    if let Ok(available) = crate::offline::availability(p, &g, &commits) {
        for (c, on_disk) in commits.iter_mut().zip(available) {
            c["local"] = json!(on_disk)
        }
    }
    let dirty = call(&[
        "status",
        "--porcelain",
        "--untracked-files=normal",
        "--",
        ".",
    ])?
    .lines()
    .count();
    Ok(
        json!({"type":"history","id":p.id,"head":head,"branch":branch,"dirty":dirty,"commits":commits,"refs":refs}),
    )
}
fn parse_ref(line: &str) -> Option<Value> {
    let mut parts = line.split('\t');
    let (oid, kind, peeled, target, full) = (
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next()?,
    );
    if !parts.next().unwrap_or_default().is_empty() {
        return None;
    }
    let hash = match (kind, target) {
        ("commit", _) => oid,
        ("tag", "commit") => peeled,
        _ => return None,
    };
    if !valid_hash(hash) {
        return None;
    }
    let (group, name) = full.strip_prefix("refs/")?.split_once('/')?;
    Some(json!({"hash":hash,"kind":group,"name":name}))
}
/// Compare tree metadata only. Disable lazy fetch, text conversions and
/// rename detection so inspecting a partial clone cannot request file bodies.
pub fn changed_files(p: &Project, git_path: &str, hash: &str, parent: &str) -> Result<Value> {
    if !valid_hash(hash) || (!parent.is_empty() && !valid_hash(parent)) {
        return Err("badRevision".into());
    }
    let exe = tool("git", git_path)?;
    let mut cmd = git(p, &exe);
    cmd.args([
        "--no-lazy-fetch",
        "diff-tree",
        "--root",
        "--no-commit-id",
        "-r",
        "--relative",
        "--no-renames",
        "--no-ext-diff",
        "--no-textconv",
        "--name-status",
        "-z",
    ]);
    if !parent.is_empty() {
        cmd.arg(parent);
    }
    let out = cmd.arg(hash).args(["--", "."]).output()?;
    if !out.status.success() {
        return Err("changesMissing".into());
    }
    let mut parts = out.stdout.split(|&b| b == 0);
    let mut files = Vec::new();
    while let (Some(kind), Some(path)) = (parts.next(), parts.next()) {
        if !path.is_empty() {
            files.push(json!([
                String::from_utf8_lossy(kind),
                String::from_utf8_lossy(path)
            ]))
        }
    }
    Ok(json!(files))
}
pub fn valid_hash(hash: &str) -> bool {
    matches!(hash.len(), 40 | 64) && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_and_peel_references() {
        let tip = "a".repeat(40);
        let tag = "b".repeat(40);
        assert_eq!(
            parse_ref(&format!("{tag}\ttag\t{tip}\tcommit\trefs/tags/first\t")).unwrap()["hash"],
            tip
        );
        assert!(parse_ref(&format!(
            "{tip}\tcommit\t\t\trefs/remotes/origin/HEAD\trefs/remotes/origin/main"
        ))
        .is_none());
        assert!(parse_ref(&format!("{tip}\tblob\t\t\trefs/tags/file\t")).is_none());
    }
    #[test]
    fn ids_are_git_objects_only() {
        assert!(!valid_hash("HEAD"));
        assert!(!valid_hash("--output=anything"));
        assert!(!valid_hash(&"g".repeat(40)));
        assert!(valid_hash(&"f".repeat(40)));
    }
    #[test]
    fn favorites_persist_in_their_own_project() {
        for dark in [true, false] {
            assert_eq!(Theme::System.dark(dark), dark);
            assert!(Theme::Dark.dark(dark));
            assert!(!Theme::Light.dark(dark));
        }
        let mut cfg:Config=serde_json::from_str(r#"{"lang":"cs","projects":[{"id":42,"root":"C:/test","port":8080,"name":"Old","path":"/"}]}"#).unwrap();
        assert_eq!(cfg.theme, Theme::System);
        let hash = "b".repeat(40);
        assert!(cfg.favorites.is_empty());
        assert!(cfg.set_favorite(42, "HEAD", true).is_err());
        assert!(cfg.set_favorite(5, &hash, true).is_err());
        cfg.set_favorite(42, &hash, true).unwrap();
        let mut loaded: Config =
            serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        assert!(loaded.favorites[&42].contains(&hash));
        loaded.set_favorite(42, &hash, false).unwrap();
        assert!(loaded.favorites.is_empty())
    }
    #[test]
    fn recover_projects_and_favorites_without_touching_missing_drives() {
        let home = std::env::temp_dir().join(format!("webdeck-recovery-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let config = home.join("projects.json");
        let project = Project {
            id: 7,
            name: "Český projekt".into(),
            root: home.join("unmounted"),
            port: 8765,
            path: "/post".into(),
        };
        let mut c = Config {
            lang: "en".into(),
            theme: Theme::Dark,
            projects: vec![project],
            ..Default::default()
        };
        c.favorites.entry(7).or_default().insert("e".repeat(40));
        fs::write(&config, serde_json::to_vec(&c).unwrap()).unwrap();
        Config::load_from(&home).unwrap();
        fs::write(&config, b"{").unwrap();
        let restored = Config::load_from(&home).unwrap();
        assert_eq!(restored.projects[0].name, "Český projekt");
        assert_eq!(restored.projects[0].port, 8765);
        assert_eq!(restored.favorites, c.favorites);
        assert_eq!(restored.theme, Theme::Dark);
        assert_eq!(restored.lang, "en");
        assert!(!home.join("unmounted").exists());
        fs::remove_dir_all(home).unwrap();
    }
    #[test]
    fn data_roundtrip() {
        let mut c = Config {
            lang: "en".into(),
            theme: Theme::Dark,
            ..Default::default()
        };
        let mut p = Project {
            id: 0,
            name: "Žlutý web".into(),
            root: std::env::current_dir().unwrap(),
            path: "/?lang=cs#uvod".into(),
            port: 8086,
        };
        assert!(c.save_project(p.clone()).is_ok());
        assert!(c.save_project(p.clone()).is_err());
        let next: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(next.projects[0].name, "Žlutý web");
        assert_eq!(next.lang, "en");
        assert_eq!(next.theme, Theme::Dark);
        p.path = "//bad".into();
        assert!(p.check().is_err());
    }
}
