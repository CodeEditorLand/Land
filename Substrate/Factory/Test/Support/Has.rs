//! # Factory::Test::Support::Has: whitespace-insensitive containment
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Needle>) -> bool` is true when the compacted `<Out>` contains
//!   the compacted `<Needle>`.

/// Whether the compacted output contains the compacted needle.
pub fn Fn(Out: &str, Needle: &str) -> bool {
	super::Compact::Fn(Out).contains(&super::Compact::Fn(Needle))
}
