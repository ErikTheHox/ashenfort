//! Where a frame's time goes (`ashenfort --measure`, `running.md`): named
//! stretches of the frame's work, timed and added up while it is on. Off -
//! as in every game - a stretch costs one read of a flag.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
/// Each stretch by name, in the order first met: milliseconds in all.
static SPANS: Mutex<Vec<(&'static str, f64)>> = Mutex::new(Vec::new());

pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// A stretch being timed: added to its name's sum when it is dropped.
pub struct Span(Option<(&'static str, f64)>);

/// Times from here to where the value returned is dropped.
pub fn span(name: &'static str) -> Span {
    Span(on().then(|| (name, crate::clock::seconds())))
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some((name, start)) = self.0 {
            add(name, (crate::clock::seconds() - start) * 1000.0);
        }
    }
}

/// Adds `ms` to `name`'s sum.
pub fn add(name: &'static str, ms: f64) {
    if !on() {
        return;
    }
    let mut spans = SPANS.lock().unwrap();
    match spans.iter_mut().find(|s| s.0 == name) {
        Some(s) => s.1 += ms,
        None => spans.push((name, ms)),
    }
}

/// The sums so far, left as they are.
pub fn peek() -> Vec<(&'static str, f64)> {
    SPANS.lock().unwrap().iter().map(|s| (s.0, s.1)).collect()
}

/// The sums so far, each set back to nothing.
pub fn take() -> Vec<(&'static str, f64)> {
    SPANS.lock().unwrap().iter_mut().map(|s| (s.0, std::mem::take(&mut s.1))).collect()
}
