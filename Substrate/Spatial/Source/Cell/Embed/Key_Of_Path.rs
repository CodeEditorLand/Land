//! # Spatial::Cell::Embed::Key_Of_Path: the canonical key of a path
//!
//! ## Contract
//!
//! - `Fn(<Parts>) -> Result<String, String>` MUST return the canonical key of a
//!   hierarchy path (see `Cell_Of_Path::Fn`).
//!
//! ## Limits
//!
//! - Delegates to `Cell_Of_Path::Fn` and `Address::Key::Fn`.

/// The canonical key of a hierarchy path (see `Cell_Of_Path`).
pub fn Fn(Parts:&[&str]) -> Result<String, String> {

	Ok(super::super::Address::Key::Fn(super::Cell_Of_Path::Fn(Parts)?))
}
