use super::{FishFile, io, too_large};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

pub(crate) fn read(path: &Path) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(FishFile::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > FishFile::MAX_BYTES {
        return Err(too_large());
    }
    Ok(bytes)
}

#[cfg(windows)]
pub(crate) fn save(name: &str, bytes: &[u8]) -> io::Result<Option<String>> {
    let (filter, extension) = if name.ends_with(".fsh") {
        ("Guppy Garden (*.fsh)\0*.fsh\0\0", "fsh\0")
    } else {
        ("Guppy Garden (*.roe)\0*.roe\0\0", "roe\0")
    };
    let Some(path) = windows::select(Some(name), filter, extension)? else {
        return Ok(None);
    };
    let directory = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(&path)?;
    Ok(Some(path.display().to_string()))
}

#[cfg(not(windows))]
pub(crate) fn save(name: &str, bytes: &[u8]) -> io::Result<Option<String>> {
    let (stem, extension) = name.rsplit_once('.').ok_or(io::ErrorKind::InvalidInput)?;
    let directory = crate::storage::directory()
        .ok_or(io::ErrorKind::NotFound)?
        .join(extension);
    std::fs::create_dir_all(&directory)?;
    let mut file = tempfile::Builder::new()
        .prefix(stem)
        .suffix(&format!(".{extension}"))
        .tempfile_in(&directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    let (_, path) = file.keep()?;
    Ok(Some(path.display().to_string()))
}

#[cfg(windows)]
pub(crate) fn choose() -> io::Result<Option<std::path::PathBuf>> {
    windows::select(
        None,
        "Guppy Garden / El-Fish (*.fsh;*.fish;*.roe)\0*.fsh;*.fish;*.roe\0\0",
        "\0",
    )
}

#[cfg(windows)]
pub(crate) fn choose_photo() -> io::Result<Option<std::path::PathBuf>> {
    windows::select(
        None,
        "PNG / JPEG (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0\0",
        "\0",
    )
}

#[cfg(windows)]
mod windows {
    use super::io;
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
    use windows_sys::Win32::UI::{Controls::Dialogs::*, Input::KeyboardAndMouse::GetActiveWindow};

    pub(super) fn select(
        suggested_name: Option<&str>,
        filter: &str,
        extension: &str,
    ) -> io::Result<Option<PathBuf>> {
        let filter: Vec<u16> = filter.encode_utf16().collect();
        let extension: Vec<u16> = extension.encode_utf16().collect();
        let mut path = vec![0_u16; 32_768];
        if let Some(name) = suggested_name {
            for (slot, unit) in path.iter_mut().zip(name.encode_utf16()) {
                *slot = unit;
            }
        }
        let mut dialog = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as u32,
            lpstrFilter: filter.as_ptr(),
            nFilterIndex: 1,
            lpstrDefExt: extension.as_ptr(),
            Flags: OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_DONTADDTORECENT,
            ..Default::default()
        };
        // The UTF-16 buffers remain alive throughout the synchronous dialog call.
        let (chosen, error) = unsafe {
            dialog.hwndOwner = GetActiveWindow();
            let chosen = if suggested_name.is_some() {
                dialog.Flags |= OFN_OVERWRITEPROMPT;
                GetSaveFileNameW(&mut dialog)
            } else {
                dialog.Flags |= OFN_FILEMUSTEXIST;
                GetOpenFileNameW(&mut dialog)
            };
            (
                chosen,
                if chosen == 0 {
                    CommDlgExtendedError()
                } else {
                    0
                },
            )
        };
        if chosen != 0 {
            let end = path
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(path.len());
            return Ok(Some(OsString::from_wide(&path[..end]).into()));
        }
        if error == 0 {
            Ok(None)
        } else {
            Err(io::Error::other(format!("Windows dialog 0x{error:04X}")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_returns_selected_bytes_and_bounds_oversized_files() {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), b"GGROE 1\n{}").unwrap();
        assert_eq!(read(file.path()).unwrap(), b"GGROE 1\n{}");
        file.as_file()
            .set_len(FishFile::MAX_BYTES as u64 + 1)
            .unwrap();
        assert_eq!(
            read(file.path()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
