//! # Hosted::File::ReadOptional: read UTF-8 text, `None` when unreadable
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<String>`: `None` when unreadable (mechanism:
//!   `Option`).
//! - `MUST` read through `std::fs::read_to_string` (mechanism: `ok`).
//!
//! ## Limits
//!
//! - Swallows the failure reason; callers that need it use `Read::Fn`.
//! - Reads the whole file into memory.

use std::path::Path;

/// Reads a file as UTF-8 text, returning `None` when unreadable.
pub fn Fn(Path:&Path) -> Option<String> {
	std::fs::read_to_string(Path).ok()
}
