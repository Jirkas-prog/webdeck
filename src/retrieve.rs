//! Explicit, one-revision downloads for trusted partial clones.
use crate::model::{git, valid_hash, Project, Result};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path, process::Stdio};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub hash: String,
    pub count: usize,
    pub remote: String,
    pub host: String,
}

fn missing(p: &Project, g: &Path, rev: &str) -> Result<Vec<String>> {
    let check = git(p, g)
        .args([
            "rev-list",
            "--objects",
            "--no-object-names",
            "--missing=print",
            rev,
        ])
        .output()?;
    if !check.status.success() {
        return Err("badRevision".into());
    }
    let text = String::from_utf8(check.stdout)?;
    let ids = text
        .lines()
        .filter_map(|s| s.strip_prefix('?'))
        .map(String::from)
        .collect::<Vec<_>>();
    if ids.iter().any(|id| !valid_hash(id)) {
        return Err("badRevision".into());
    }
    Ok(ids)
}
fn offer(p: &Project, g: &Path, hash: &str, count: usize) -> Option<Offer> {
    // Use only the configured promisor. Never take a URL or object list from the UI.
    let info = git(p, g)
        .args([
            "config",
            "--type=bool",
            "--get-regexp",
            r"^remote\..*\.promisor$",
        ])
        .output()
        .ok()?;
    let raw = String::from_utf8(info.stdout).ok()?;
    let remote = raw
        .lines()
        .find_map(|line| line.strip_prefix("remote.")?.strip_suffix(".promisor true"))?;
    if remote.is_empty()
        || remote.starts_with('-')
        || !remote
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return None;
    }
    let result = git(p, g)
        .args(["remote", "get-url", remote])
        .output()
        .ok()?;
    if !result.status.success() {
        return None;
    }
    let url = String::from_utf8(result.stdout).ok()?;
    let host = if let Some(value) = url.trim().strip_prefix("https://") {
        let authority = value.split('/').next()?;
        let domain = authority.rsplit('@').next()?;
        if domain.is_empty()
            || !domain
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b))
        {
            return None;
        }
        domain.to_owned()
    } else if url.starts_with("file:///") {
        String::from("file:///")
    } else {
        return None;
    };
    Some(Offer {
        hash: hash.to_owned(),
        count,
        remote: remote.to_owned(),
        host,
    })
}
fn fetch(p: &Project, g: &Path, plan: &Offer, ids: &[String]) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let protocol = if plan.host == "file:///" {
        "protocol.file.allow=always"
    } else {
        "protocol.https.allow=always"
    };
    let mut child = git(p, g)
        .env("GCM_INTERACTIVE", "never")
        .args([
            "--no-lazy-fetch",
            "-c",
            "protocol.allow=never",
            "-c",
            protocol,
            "-c",
            "credential.interactive=false",
            "-c",
            "fetch.writeCommitGraph=false",
            "fetch",
            "--no-tags",
            "--no-write-fetch-head",
            "--no-recurse-submodules",
            "--no-auto-maintenance",
            "--no-write-commit-graph",
            "--no-prune",
            "--no-prune-tags",
            "--refmap=",
            "--filter=blob:none",
            "--stdin",
            &plan.remote,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let mut pipe = child.stdin.take().ok_or("fetchFailed")?;
    let wrote = ids.iter().try_for_each(|id| writeln!(pipe, "{id}"));
    drop(pipe);
    if !child.wait()?.success() || wrote.is_err() {
        return Err("fetchFailed".into());
    }
    Ok(())
}
pub fn ensure(
    p: &Project,
    g: &Path,
    dir: &Path,
    hash: &str,
    rev: &str,
    consent: Option<&Offer>,
) -> Result<()> {
    let ids = missing(p, g, rev)?;
    if ids.is_empty() {
        return Ok(());
    }
    let plan = offer(p, g, hash, ids.len()).ok_or("partial")?;
    fs::write(dir.join("offer.json"), serde_json::to_vec(&plan)?)?;
    if Some(&plan) != consent {
        return Err("partial".into());
    }
    fs::write(dir.join("phase"), "fetch")?;
    fetch(p, g, &plan, &ids).map_err(|_| "fetchFailed")?;
    let rest = missing(p, g, rev)?;
    if !rest.is_empty() {
        let next = Offer {
            count: rest.len(),
            ..plan
        };
        fs::write(dir.join("offer.json"), serde_json::to_vec(&next)?)?;
        return Err("partial".into());
    }
    fs::write(dir.join("phase"), "extract")?;
    Ok(())
}
