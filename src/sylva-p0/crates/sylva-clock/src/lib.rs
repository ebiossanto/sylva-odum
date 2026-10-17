//! Sylva P0 — Logical Clock
//!
//! Deterministic tick-based logical clock for the simulator.

use serde::{Deserialize, Serialize};
use sylva_domain::Tick;

/// A logical clock that tracks tick progression deterministically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicalClock {
    current_tick: Tick,
    logical_counter: u64,
}

impl LogicalClock {
    pub fn new() -> Self {
        Self { current_tick: Tick::new(0), logical_counter: 0 }
    }

    pub fn current_tick(&self) -> Tick {
        self.current_tick
    }

    pub fn logical_counter(&self) -> u64 {
        self.logical_counter
    }

    /// Advance to the next tick, incrementing the logical counter.
    pub fn advance(&mut self) -> (Tick, u64) {
        self.current_tick = self.current_tick.next();
        self.logical_counter += 1;
        (self.current_tick, self.logical_counter)
    }

    /// Set the logical counter (used when processing events within a tick).
    pub fn tick_logical(&mut self) -> u64 {
        self.logical_counter += 1;
        self.logical_counter
    }

    /// Create a clock at a specific tick (for snapshot restoration).
    pub fn at_tick(tick: Tick, logical_counter: u64) -> Self {
        Self { current_tick: tick, logical_counter }
    }
}

impl Default for LogicalClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_clock_starts_at_zero() {
        let clock = LogicalClock::new();
        assert_eq!(clock.current_tick(), Tick::new(0));
        assert_eq!(clock.logical_counter(), 0);
    }

    #[test]
    fn advance_increments_both() {
        let mut clock = LogicalClock::new();
        let (tick, counter) = clock.advance();
        assert_eq!(tick, Tick::new(1));
        assert_eq!(counter, 1);
    }

    #[test]
    fn tick_logical_does_not_advance_tick() {
        let mut clock = LogicalClock::new();
        clock.tick_logical();
        assert_eq!(clock.current_tick(), Tick::new(0));
        assert_eq!(clock.logical_counter(), 1);
    }

    #[test]
    fn restore_from_snapshot() {
        let clock = LogicalClock::at_tick(Tick::new(100), 500);
        assert_eq!(clock.current_tick(), Tick::new(100));
        assert_eq!(clock.logical_counter(), 500);
    }
}
