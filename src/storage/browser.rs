use super::{ColorModel, Garden, decode, snapshot};
use std::io;
use wasm_bindgen::JsValue;

pub type Slot = &'static str;
pub type Writer = ();

pub fn label(key: &str) -> &str {
    key
}

fn error(value: JsValue) -> io::Error {
    io::Error::other(format!("{value:?}"))
}

fn local_storage() -> io::Result<web_sys::Storage> {
    web_sys::window()
        .ok_or_else(|| io::Error::other("Окно браузера недоступно"))?
        .local_storage()
        .map_err(error)?
        .ok_or_else(|| io::Error::other("Хранилище браузера недоступно"))
}

pub(super) fn slot_exists(key: &str) -> bool {
    local_storage()
        .and_then(|storage| storage.get_item(key).map_err(error))
        .is_ok_and(|value| value.is_some())
}

pub(super) fn remove_slot(key: &str) -> io::Result<()> {
    local_storage()?.remove_item(key).map_err(error)
}

pub fn load(key: &str, model: ColorModel) -> io::Result<Garden> {
    decode(&read_bytes(key)?, model)
}

pub(super) fn read_bytes(key: &str) -> io::Result<Vec<u8>> {
    let value = local_storage()?
        .get_item(key)
        .map_err(error)?
        .ok_or(io::ErrorKind::NotFound)?;
    Ok(value.into_bytes())
}

pub fn save(key: &str, garden: &Garden) -> io::Result<()> {
    write_json(key, &snapshot(garden))
}

pub(super) fn write_json(key: &str, value: &impl serde::Serialize) -> io::Result<()> {
    let value = serde_json::to_string(value)?;
    local_storage()?.set_item(key, &value).map_err(error)
}
