//! The scroll position of a list name too long for its row.

use std::time::{Duration, Instant};

/// Milliseconds per one-column step (about four columns a second).
const STEP_MS: u128 = 250;

/// Scrolls the highlighted row's name. The step comes from the time (the loop's
/// [`crate::app::clock::Clock`]) rather than a frame count, so the pace stays steady whatever triggered
/// each redraw (a tick or a keypress). It restarts from the first character
/// each time the highlight moves, so a name never opens mid-scroll.
pub struct Marquee {
    start: Instant,
    row: Option<usize>,
    base: usize,
}

impl Marquee {
    /// A marquee whose steps count from `start`.
    pub fn new(start: Instant) -> Self {
        Self {
            start,
            row: None,
            base: 0,
        }
    }

    /// The scroll offset for the frame drawn at `now`, with `row` highlighted.
    pub fn tick(&mut self, row: Option<usize>, now: Instant) -> usize {
        self.tick_at(row, now.saturating_duration_since(self.start))
    }

    fn tick_at(&mut self, row: Option<usize>, elapsed: Duration) -> usize {
        let global = (elapsed.as_millis() / STEP_MS) as usize;
        if row != self.row {
            self.row = row;
            self.base = global;
        }
        global.saturating_sub(self.base)
    }
}

#[cfg(test)]
mod tests;
