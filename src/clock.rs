//! The time, wherever the game runs. A browser gives a program no clock of
//! its own - `std::time` stops the program there - so in a browser the
//! window hands over the page's (`set`), and everything asks here.

/// In a browser: where the time comes from, seconds since 1970.
#[cfg(target_arch = "wasm32")]
static PAGE: std::sync::OnceLock<fn() -> f64> = std::sync::OnceLock::new();

/// In a browser: the page's clock (seconds since 1970), handed over once by
/// the window as it opens. Till then the time stands at 0.
#[cfg(target_arch = "wasm32")]
pub fn set(page: fn() -> f64) {
    let _ = PAGE.set(page);
}

/// Seconds since the start of 1970.
pub fn unix() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return PAGE.get().map_or(0.0, |now| now());
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// A stopwatch, for how long a piece of work took: seconds since some
/// moment, the same moment every time it is asked.
pub fn seconds() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return unix();
    #[cfg(not(target_arch = "wasm32"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
    }
}
