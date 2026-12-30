//! Per-user recovery for the existing JSON documents. Keep valid JSON authoritative:
//! a previous app version can still edit it.
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use serde::de::DeserializeOwned;
use std::{fs, io, path::Path};

const STATE: TableDefinition<&str, &[u8]> = TableDefinition::new("documents_v1");
const CACHE: usize = 1024 * 1024;

fn snapshot(path: &Path) -> Result<Option<Vec<u8>>, redb::Error> {
    let file = path.with_file_name("state.redb");
    if !file.exists() {
        return Ok(None);
    }
    let mut builder = Database::builder();
    builder.set_cache_size(CACHE);
    let read = match builder.open_read_only(&file) {
        Ok(db) => db.begin_read()?,
        // After an interrupted commit redb may need write access to repair its journal.
        Err(_) => builder.open(&file)?.begin_read()?,
    };
    let table = match read.open_table(STATE) {
        Ok(t) => t,
        Err(redb::TableError::TableDoesNotExist(_)) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let result = table.get(key(path))?.map(|v| v.value().to_vec());
    Ok(result)
}

fn key(path: &Path) -> &str {
    path.file_name()
        .and_then(|n| n.to_str())
        .expect("fixed document name")
}

fn checkpoint(path: &Path, bytes: &[u8]) -> Result<(), redb::Error> {
    let db = Database::builder()
        .set_cache_size(CACHE)
        .create(path.with_file_name("state.redb"))?;
    let write = db.begin_write()?;
    // Do not publish a stale snapshot if another process replaced the file.
    if fs::read(path).is_ok_and(|current| current == bytes) {
        write.open_table(STATE)?.insert(key(path), bytes)?;
        write.commit()?;
    }
    Ok(())
}

pub fn load<T: DeserializeOwned>(path: &Path, valid: impl Fn(&T) -> bool) -> io::Result<Option<T>> {
    let parse = |bytes: &[u8]| serde_json::from_slice::<T>(bytes).ok().filter(&valid);
    let json = match fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let saved = snapshot(path);
    if let Some(bytes) = json.as_deref() {
        if let Some(value) = parse(bytes) {
            if saved.as_ref().ok().and_then(|s| s.as_deref()) != Some(bytes) {
                // Storage failures must not make a readable legacy profile unusable.
                let _ = checkpoint(path, bytes);
            }
            return Ok(Some(value));
        }
    }
    match saved.map_err(io::Error::other)? {
        Some(bytes) => parse(&bytes)
            .map(Some)
            .ok_or(io::ErrorKind::InvalidData.into()),
        None if json.is_none() => Ok(None),
        None => Err(io::ErrorKind::InvalidData.into()),
    }
}

pub fn save(path: &Path, value: &impl serde::Serialize) -> io::Result<()> {
    use io::Write;
    let bytes = serde_json::to_vec_pretty(value)?;
    fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(&bytes)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, path)?;
    // The JSON replacement is already durable. A later load can retry the mirror.
    let _ = checkpoint(path, &bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrate_reopen_recover_and_validate() {
        let dir = std::env::temp_dir().join(format!(
            "{}-documents-{}-{:?}",
            env!("CARGO_PKG_NAME"),
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("prefs.json");
        let other = dir.join("profiles.json");
        let load_file = || load(&file, |n: &u32| *n <= 100);
        assert!(load_file().unwrap().is_none());
        fs::write(&file, b"21").unwrap();
        assert_eq!(load_file().unwrap(), Some(21));
        save(&other, &"Český profil").unwrap();
        fs::write(&file, b"22").unwrap(); // change made by an older build
        assert_eq!(load_file().unwrap(), Some(22));
        fs::write(&file, b"999").unwrap();
        assert_eq!(load_file().unwrap(), Some(22));
        save(&file, &42).unwrap();
        fs::write(&file, b"{").unwrap();
        assert_eq!(load_file().unwrap(), Some(42));
        assert_eq!(fs::read(&file).unwrap(), b"{");
        fs::remove_file(&other).unwrap();
        assert_eq!(
            load::<String>(&other, |_| true).unwrap().as_deref(),
            Some("Český profil")
        );
        fs::remove_file(dir.join("state.redb")).unwrap();
        assert!(load_file().is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
