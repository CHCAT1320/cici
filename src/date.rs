//! Wall-clock helpers.

#[cfg(not(target_family = "wasm"))]
pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[cfg(target_family = "wasm")]
pub fn now() -> f64 {
    js_sys::Date::now() / 1000.0
}

/// UTC is the same instant as [`now`].
#[inline]
pub fn now_utc() -> f64 {
    now()
}
