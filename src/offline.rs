//! Determine which revisions of a partial clone are locally readable.
//! Use one Git process. Read only directory trees and blob metadata, never file contents.
use crate::model::{git, valid_hash, Project, Result};
use serde_json::Value;
use std::{
    collections::HashMap,
    fmt::Write as FmtWrite,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{ChildStdin, ChildStdout, Stdio},
    time::{Duration, Instant},
};

struct Batch {
    writer: ChildStdin,
    reader: BufReader<ChildStdout>,
    memo: HashMap<String, bool>,
    start: Instant,
}
impl Batch {
    fn request(&mut self, operation: &str, id: &str) -> Result<String> {
        if self.start.elapsed() > Duration::from_secs(8) {
            return Err("offlineTimeout".into());
        }
        writeln!(self.writer, "{operation} {id}")?;
        self.writer.flush()?;
        let mut line = String::new();
        if self.reader.read_line(&mut line)? == 0 {
            return Err("offlineUnavailable".into());
        }
        Ok(line.trim_end().to_owned())
    }
    fn contains(&mut self, id: &str, tree: bool, depth: usize) -> Result<bool> {
        if depth > 256 {
            return Err("treeDepth".into());
        }
        if let Some(ok) = self.memo.get(id) {
            return Ok(*ok);
        }
        let header = self.request(if tree { "contents" } else { "info" }, id)?;
        let result = if header.ends_with(" missing") {
            false
        } else if tree {
            let parts = header.split_whitespace().collect::<Vec<_>>();
            if parts.len() != 3 || parts[1] != "tree" || !valid_hash(parts[0]) {
                return Err("treeType".into());
            }
            let size: usize = parts[2].parse()?;
            if size > 32 * 1024 * 1024 {
                return Err("treeSize".into());
            }
            let mut data = vec![0; size + 1];
            self.reader.read_exact(&mut data)?;
            self.children(&data[..size], parts[0].len() / 2, depth)?
        } else {
            header.starts_with(id) && header.contains(" blob ")
        };
        self.memo.insert(id.to_owned(), result);
        Ok(result)
    }
    fn children(&mut self, mut data: &[u8], width: usize, depth: usize) -> Result<bool> {
        // Each entry contains an ASCII mode, a filename, a NUL and a raw object ID.
        while !data.is_empty() {
            let end = data.iter().position(|&b| b == 0).ok_or("badTree")?;
            let mode = data[..end].split(|b| *b == b' ').next().ok_or("badMode")?;
            let entry = data.get(end + 1..end + 1 + width).ok_or("badEntry")?;
            data = &data[end + 1 + width..];
            if mode == b"160000" || mode == b"120000" {
                return Ok(false);
            }
            let mut hash = String::with_capacity(width * 2);
            for b in entry {
                write!(&mut hash, "{b:02x}")?
            }
            if !self.contains(&hash, mode == b"40000", depth + 1)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
pub fn availability(p: &Project, g: &Path, commits: &[Value]) -> Result<Vec<bool>> {
    let config = git(p, g)
        .args([
            "config",
            "--get-regexp",
            r"^(remote\..*\.promisor|extensions\.partialclone)$",
        ])
        .output()?;
    if !config.status.success() {
        return Err("fullClone".into());
    }
    let prefix = git(p, g).args(["rev-parse", "--show-prefix"]).output()?;
    let path = String::from_utf8(prefix.stdout)?;
    let path = path.trim_end_matches(['\r', '\n', '/']);
    if !prefix.status.success() || path.contains(['\n', '\r']) {
        return Err("badPrefix".into());
    }
    let mut child = git(p, g)
        .args(["--no-lazy-fetch", "cat-file", "--batch-command"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut batch = Batch {
        writer: child.stdin.take().unwrap(),
        reader: BufReader::new(child.stdout.take().unwrap()),
        memo: HashMap::new(),
        start: Instant::now(),
    };
    let result: Result<Vec<bool>> = commits
        .iter()
        .map(|c| {
            let tree = c["tree"]
                .as_str()
                .filter(|s| valid_hash(s))
                .ok_or("badTree")?;
            if path.is_empty() {
                return batch.contains(tree, true, 0);
            }
            let header = batch.request("info", &format!("{tree}:{path}"))?;
            if !header.contains(" tree ") {
                return Ok(false);
            }
            let sub = header
                .split_whitespace()
                .next()
                .filter(|s| valid_hash(s))
                .ok_or("badTree")?;
            batch.contains(sub, true, 0)
        })
        .collect();
    drop(batch);
    if result.is_err() {
        let _ = child.kill();
    }
    child.wait()?;
    result
}
