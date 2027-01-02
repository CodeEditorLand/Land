//! # Hosted::Debounce::Tick_Outcome::Tick_Outcome: what one generation-checked tick did
//!
//! ## Contract
//!
//! - `Ready { Entries }`: the generation matched, the tick advanced the
//!   generation, and every entry whose deadline was at or before `Now` was
//!   removed and returned in ascending key order (never empty).
//! - `Pending`: the generation matched and the tick advanced the generation,
//!   but nothing was ready yet; the owner re-arms from `Arm_After()`.
//! - `Stale`: the generation did not match; nothing changed and the tick was
//!   counted as stale.
//! - `Closed`: the coalescer was disposed; nothing changed.
//!
//! ## Limits
//!
//! - `Ready` returns only the aged entries; later entries stay pending for the
//!   next timer.

/// Result of one `Coalescer::Tick`.
#[derive(Debug)]
pub enum Tick_Outcome<Key, Value> {
	/// Aged entries removed by this tick, ascending by key.
	Ready {
		/// The aged `(Key, Value)` pairs.
		Entries: Vec<(Key, Value)>,
	},

	/// Matching generation, but no entry has reached its deadline.
	Pending,

	/// Generation mismatch; ignored and counted.
	Stale,

	/// The coalescer was disposed.
	Closed,
}
