//! # Hosted::Platform::Process::Usage::Subtract: saturating CPU delta and later peak
//!
//! ## Contract
//!
//! - `Fn(Before, After) -> Struct::Struct`: saturating CPU delta between two
//!   usage snapshots and the later high-water peak; `None` stays `None`.
//!
//! ## Limits
//!
//! - Pure arithmetic over snapshots; no OS calls.

/// Subtract two usage snapshots.
pub fn Fn(
	Before: super::Struct::Struct,

	After: super::Struct::Struct,
) -> super::Struct::Struct {
	super::Struct::Struct {
		CPU_Millis: match (Before.CPU_Millis, After.CPU_Millis) {
			(Some(First), Some(Last)) => Some(Last.saturating_sub(First)),

			_ => None,
		},

		Peak_Memory_Bytes: After.Peak_Memory_Bytes,
	}
}
