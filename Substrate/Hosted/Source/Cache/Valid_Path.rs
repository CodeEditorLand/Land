//! # Hosted::Cache::Valid_Path: manifest path shape check
//!
//! ## Contract
//!
//! - `Fn(Value) -> bool`: true when non-empty and free of tab, LF, CR and NUL.
//!
//! ## Limits
//!
//! - Shape only; does not check filesystem safety or existence.

/// Whether a manifest path can be stored on one TSV line.
pub fn Fn(Value:&str) -> bool {

	!Value.is_empty()

		&& !Value.contains('\t')

		&& !Value.contains('\n')

		&& !Value.contains('\r')

		&& !Value.contains('\0')
}
