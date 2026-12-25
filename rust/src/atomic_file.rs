//! Shared atomic file replacement for local node snapshots and archives.
//! A unique create_new temporary file prevents concurrent writers in one process
//! from truncating each other's staging files.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn temporary_path(path: &Path, sequence: u64) -> io::Result<PathBuf> {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".tmp-{}-{sequence}", std::process::id()));
    Ok(PathBuf::from(name))
}

/// Write bytes to a uniquely-created sibling file, sync it, then atomically rename.
/// The parent directory is synced on Unix after the rename for stronger crash durability.
pub fn write_atomic(path: impl AsRef<Path>, bytes: &[u8]) -> io::Result<()> {
    let path = path.as_ref();
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;

    let (temp_path, mut file) = (0..1024)
        .find_map(|_| {
            let sequence = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let candidate = temporary_path(path, sequence).ok()?;
            match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                Ok(file) => Some(Ok((candidate, file))),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(error)),
            }
        })
        .unwrap_or_else(|| Err(io::Error::new(io::ErrorKind::AlreadyExists, "could not allocate a unique temporary file")))?;

    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, path)?;
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn concurrent_writers_do_not_share_or_truncate_staging_files() {
        let folder = std::env::temp_dir().join(format!("ahmcoin-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let target = folder.join("state.json");
        let workers = (0..12).map(|index| {
            let target = target.clone();
            thread::spawn(move || {
                let payload = format!("writer-{index}-{}", "x".repeat(4096));
                write_atomic(&target, payload.as_bytes()).unwrap();
            })
        }).collect::<Vec<_>>();
        for worker in workers {
            worker.join().unwrap();
        }
        let final_bytes = fs::read(&target).unwrap();
        let final_text = String::from_utf8(final_bytes).unwrap();
        assert!(final_text.starts_with("writer-"));
        assert!(final_text.len() == 4105 || final_text.len() == 4106);
        assert!(final_text.ends_with(&"x".repeat(4096)));
        let entries = fs::read_dir(&folder).unwrap().count();
        assert_eq!(entries, 1, "temporary staging files must be cleaned up");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn creates_parent_directories_and_replaces_existing_file() {
        let folder = std::env::temp_dir().join(format!("ahmcoin-atomic-parent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let target = folder.join("nested").join("state.bin");
        write_atomic(&target, b"first").unwrap();
        write_atomic(&target, b"second").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"second");
        fs::remove_dir_all(folder).unwrap();
    }
}
