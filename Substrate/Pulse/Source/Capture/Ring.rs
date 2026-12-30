//! # Pulse::Capture::Ring: a bounded ring of captured records
//!
//! ## Contract
//!
//! - `Struct` MUST bound the ring to `Capacity` entries, drop the oldest on
//!   overflow and count every dropped entry.
//!
//! ## Limits
//!
//! - In-process only; not durable storage.

pub mod Capacity;

pub mod Drain;

pub mod Dropped_Count;

pub mod ImplCapture;

pub mod Is_Empty;

pub mod Last;

pub mod Len;

pub mod Matching;

pub mod New;

pub mod Push;

/// A bounded ring of captured records.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Maximum entries retained.
	pub Capacity:usize,

	/// Retained entries, oldest first.
	pub Entries:VecDeque<crate::Record::Entry::Struct>,

	/// Entries dropped because the ring was full.
	pub Dropped:usize,
}

use std::collections::VecDeque;
