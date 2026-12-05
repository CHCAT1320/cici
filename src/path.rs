use std::path::{Path, PathBuf};
use std::sync::Mutex;

static ASSETS_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Sets the folder used to resolve relative asset paths.
pub fn set_pc_assets_folder(path: impl AsRef<Path>) {
    *ASSETS_DIR.lock().unwrap() = Some(path.as_ref().to_path_buf());
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn resolve(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path.is_absolute() {
        return path.to_path_buf();
    }
    match ASSETS_DIR.lock().unwrap().as_ref() {
        Some(dir) => dir.join(path),
        None => path.to_path_buf(),
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn load_file(path: impl AsRef<Path>) -> crate::Result<Vec<u8>> {
    Ok(std::fs::read(resolve(path))?)
}

#[cfg(not(target_family = "wasm"))]
pub fn load_string(path: impl AsRef<Path>) -> crate::Result<String> {
    Ok(std::fs::read_to_string(resolve(path))?)
}

#[cfg(not(target_family = "wasm"))]
pub async fn load_file_async(path: impl AsRef<Path>) -> crate::Result<Vec<u8>> {
    load_file(path)
}

#[cfg(not(target_family = "wasm"))]
pub async fn load_string_async(path: impl AsRef<Path>) -> crate::Result<String> {
    load_string(path)
}

#[cfg(target_family = "wasm")]
pub async fn load_file_async(path: impl AsRef<Path>) -> crate::Result<Vec<u8>> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let path = path.as_ref().to_string_lossy().to_string();
    let window = web_sys::window().ok_or_else(|| crate::msg("no browser window"))?;
    let response = JsFuture::from(window.fetch_with_str(&path))
        .await
        .map_err(|err| crate::msg(format!("fetch failed: {err:?}")))?;
    let response: web_sys::Response = response
        .dyn_into()
        .map_err(|_| crate::msg("fetch did not return a Response"))?;
    if !response.ok() {
        return Err(crate::msg(format!(
            "HTTP {} while loading {path}",
            response.status()
        )));
    }
    let buffer = JsFuture::from(
        response
            .array_buffer()
            .map_err(|err| crate::msg(format!("array_buffer failed: {err:?}")))?,
    )
    .await
    .map_err(|err| crate::msg(format!("read failed: {err:?}")))?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

#[cfg(target_family = "wasm")]
pub async fn load_string_async(path: impl AsRef<Path>) -> crate::Result<String> {
    let bytes = load_file_async(path).await?;
    String::from_utf8(bytes).map_err(|err| crate::msg(format!("invalid utf-8: {err}")))
}
