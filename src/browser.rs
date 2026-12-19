//! Where the save lives in a browser: the page's local storage, with paths as keys.

use std::{
    io,
    path::{Path, PathBuf},
};
use web_sys::{Storage, js_sys::Reflect, wasm_bindgen::JsValue, window};

/// The page holds the claim itself until it is closed.
pub type Lock = ();

pub fn default_path() -> Option<PathBuf> {
    Some("eternal-sleep/save.json".into())
}

/// web/index.html asks the browser for the claim before it starts the game, because
/// the answer takes a moment, and leaves it in this variable.
pub fn claim(_path: &Path) -> io::Result<Option<Lock>> {
    let alone = Reflect::get(&JsValue::from(window()), &"eternalSleepAlone".into()).map_err(error)?;
    match alone.as_bool() {
        Some(alone) => Ok(alone.then_some(())),
        None => Err(io::Error::other("the page could not claim the save")),
    }
}

pub fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    Ok(storage()?.get_item(key(path)?).map_err(error)?.map(String::into_bytes))
}

pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let text = std::str::from_utf8(bytes).map_err(io::Error::other)?;
    storage()?.set_item(key(path)?, text).map_err(error)
}

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(bytes) = read(from)? {
        write(to, &bytes)?;
        storage()?.remove_item(key(from)?).map_err(error)?;
    }
    Ok(())
}

/// Browsers refuse it when the player has turned off site data.
fn storage() -> io::Result<Storage> {
    let storage = window().map(|w| w.local_storage()).transpose().map_err(error)?;
    storage.flatten().ok_or_else(|| io::Error::other("the browser has no local storage"))
}

fn key(path: &Path) -> io::Result<&str> {
    path.to_str().ok_or_else(|| io::Error::other("a key has to be text"))
}

fn error(value: JsValue) -> io::Error {
    io::Error::other(format!("{value:?}"))
}

/// Gives a screen reader in the page what the game says: the news, or the name of the control in
/// focus, into the hidden elements of web/index.html. Words that are already there are not read
/// again, so a repeat differs from them by a mark that is not heard.
pub fn say(id: &str, text: &str) {
    let Some(element) = window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id)) else {
        return;
    };
    let text = if element.text_content().as_deref() == Some(text) {
        format!("{text}\u{200B}")
    } else {
        text.to_owned()
    };
    element.set_text_content(Some(&text));
}
