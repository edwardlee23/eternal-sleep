//! Where the save lives on a computer: a file, with another one locked beside it.

use std::{
    fs::{self, File, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Holds the claim on the save until it is dropped.
pub type Lock = File;

/// ETERNAL_SLEEP_SAVE overrides the place, so a test run leaves the real save alone.
pub fn default_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ETERNAL_SLEEP_SAVE") {
        return Some(path.into());
    }
    Some(dirs::data_dir()?.join("eternal-sleep").join("save.json"))
}

pub fn claim(path: &Path) -> io::Result<Option<Lock>> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let lock = File::create(path.with_extension("lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

/// None when there is nothing yet.
pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes beside the file and swaps it in, so a crash cannot leave half of it.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("tmp");
    let mut file = File::create(&fresh)?;
    file.write_all(bytes)?;
    // Without this a power cut could leave the new name on an empty file.
    file.sync_all()?;
    drop(file);
    fs::rename(&fresh, path)
}

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}
