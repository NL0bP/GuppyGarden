use super::{ColorModel, Garden, decode, snapshot};
use directories::ProjectDirs;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub type Slot = PathBuf;
pub type Writer = fs::File;

pub fn directory() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("GUPPY_GARDEN_DATA_DIR").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    ProjectDirs::from("org", "GuppyGarden", "GuppyGarden")
        .map(|dirs| dirs.data_local_dir().to_owned())
}

pub fn file_in(dir: &Path, model: ColorModel) -> Slot {
    dir.join(match model {
        ColorModel::Classic => "garden.json",
        ColorModel::Blond => "blond.json",
    })
}

pub fn label(path: &Path) -> std::path::Display<'_> {
    path.display()
}

pub fn lock_directory(dir: &Path) -> io::Result<Writer> {
    fs::create_dir_all(dir)?;
    // Keep the handle open while this process can replace either save.
    let lock = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("nursery.lock"))?;
    lock.try_lock()?;
    Ok(lock)
}

pub fn load(path: &Path, model: ColorModel) -> io::Result<Garden> {
    decode(&fs::read(path)?, model)
}

pub fn save(path: &Path, garden: &Garden) -> io::Result<()> {
    write_json(path, &snapshot(garden))
}

pub(super) fn read_bytes(path: &Path) -> io::Result<Vec<u8>> {
    fs::read(path)
}

pub(super) fn slot_exists(path: &Path) -> bool {
    path.is_file()
}

pub(super) fn remove_slot(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub(super) fn write_json(path: &Path, value: &impl serde::Serialize) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut tmp, value)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
