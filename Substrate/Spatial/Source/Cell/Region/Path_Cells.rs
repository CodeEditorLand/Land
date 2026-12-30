//! # Spatial::Cell::Region::Path_Cells: split a `>`-joined path
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Vec<String>` MUST return the path's cells, in path order,
//!   skipping empty segments.
//!
//! ## Limits
//!
//! - Splits on `>` only.

/// The path's cells, in path order.
pub fn Fn(Path:&str) -> Vec<String> {

	Path.split('>').filter(|Each| !Each.is_empty()).map(String::from).collect()
}
