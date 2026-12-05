#[cfg(target_family = "wasm")]
pub(crate) fn info(message: &str) {
    web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(message));
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn info(message: &str) {
    println!("{message}");
}

#[cfg(target_family = "wasm")]
pub(crate) fn error(message: &str) {
    web_sys::console::error_1(&wasm_bindgen::JsValue::from_str(message));
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn error(message: &str) {
    eprintln!("{message}");
}
