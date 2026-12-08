//! The wall clock as the screen shows it. A headless render freezes it for the whole process
//! ([`freeze`]), and a test freezes it on its own thread ([`freeze_here`]), so the playhead,
//! "running 0:42" and the log's times read the same on every run and in every time zone, and the
//! goldens in `goldens/` don't drift. Read time that a view shows only through [`since`] and
//! [`time_of_day`].
//!
//! A job's worker thread writes its own log lines, so those read a frozen clock only under the
//! process-wide [`freeze`]: a test's [`freeze_here`] doesn't reach them.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// What [`since`] says on a frozen clock, whatever the instant: 1.5 s, the `--at` that headless
/// renders and the goldens use. A render at another `--at` still reads 1.5 s here.
const FROZEN_SINCE: f64 = 1.5;

/// What [`time_of_day`] says on a frozen clock.
const FROZEN_TIME_OF_DAY: &str = "08:00:00.000";

/// Whether the clock is frozen for the whole process: a headless render.
static FROZEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Whether this thread's clock is frozen. Tests run side by side, each on its own thread.
    static FROZEN_HERE: Cell<bool> = const { Cell::new(false) };
}

/// Stops the clock for the rest of the process, on every thread.
pub fn freeze() {
    FROZEN.store(true, Ordering::Relaxed);
}

/// Stops the clock on this thread alone.
#[cfg(test)]
pub fn freeze_here() {
    FROZEN_HERE.set(true);
}

fn frozen() -> bool {
    FROZEN_HERE.get() || FROZEN.load(Ordering::Relaxed)
}

/// Seconds since `at`.
pub fn since(at: Instant) -> f64 {
    if frozen() { FROZEN_SINCE } else { at.elapsed().as_secs_f64() }
}

/// The local time of day: `now()`, or a fixed time on a frozen clock.
pub fn time_of_day(now: impl FnOnce() -> String) -> String {
    if frozen() { FROZEN_TIME_OF_DAY.to_owned() } else { now() }
}
