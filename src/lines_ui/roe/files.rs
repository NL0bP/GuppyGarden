use guppy_garden::breeding_room::{FishFile, RoeError};
use std::io;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(windows)]
pub(in crate::lines_ui) use native::{choose, choose_photo};
#[cfg(not(target_arch = "wasm32"))]
pub(super) use native::{read, save};

fn too_large() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, RoeError::TooLarge.message())
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use crate::egui;
    use guppy_garden::localization::pick;
    use std::sync::{Arc, Mutex};
    use wasm_bindgen::prelude::*;

    pub(crate) enum ReadError {
        TooLarge,
        Failed,
    }

    type ReadResult = Result<Option<Vec<u8>>, ReadError>;
    pub(crate) type PendingRead = Arc<Mutex<Option<ReadResult>>>;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(catch, js_namespace = window, js_name = chooseGuppyRoe)]
        fn choose_file(max_bytes: usize, callback: &JsValue, accept: &str) -> Result<(), JsValue>;
        #[wasm_bindgen(catch, js_namespace = window, js_name = downloadGuppyRoe)]
        fn download_file(name: &str, bytes: &[u8]) -> Result<(), JsValue>;
    }

    pub(crate) fn choose(ctx: &egui::Context) -> PendingRead {
        begin_read(ctx, FishFile::MAX_BYTES, ".fsh,.fish,.roe")
    }

    pub(crate) fn choose_photo(ctx: &egui::Context, max_bytes: usize) -> PendingRead {
        begin_read(ctx, max_bytes, ".png,.jpg,.jpeg")
    }

    fn begin_read(ctx: &egui::Context, max_bytes: usize, accept: &str) -> PendingRead {
        let pending = Arc::new(Mutex::new(None));
        let result = pending.clone();
        let ctx = ctx.clone();
        let callback = Closure::once(move |status: u8, bytes: Vec<u8>| {
            let outcome = match status {
                0 => Ok(None),
                1 => Ok(Some(bytes)),
                2 => Err(ReadError::TooLarge),
                _ => Err(ReadError::Failed),
            };
            *result.lock().unwrap() = Some(outcome);
            ctx.request_repaint();
        });
        match choose_file(max_bytes, callback.as_ref(), accept) {
            Ok(()) => callback.forget(),
            Err(_) => *pending.lock().unwrap() = Some(Err(ReadError::Failed)),
        }
        pending
    }

    fn read_error() -> io::Error {
        io::Error::other(pick(
            "Не удалось прочитать файл.",
            "The file could not be read.",
        ))
    }

    pub(crate) fn take_result(pending: &PendingRead) -> Option<io::Result<Option<Vec<u8>>>> {
        pending.lock().unwrap().take().map(|result| {
            result.map_err(|error| match error {
                ReadError::TooLarge => too_large(),
                ReadError::Failed => read_error(),
            })
        })
    }

    pub(crate) fn save(name: &str, bytes: &[u8]) -> io::Result<Option<String>> {
        download_file(name, bytes).map_err(|_| {
            io::Error::other(pick(
                "Браузер не смог скачать файл.",
                "The browser could not download the file.",
            ))
        })?;
        Ok(Some(name.into()))
    }
}

#[cfg(target_arch = "wasm32")]
pub(in crate::lines_ui) use browser::{PendingRead, choose, choose_photo, save, take_result};
