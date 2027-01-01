//! # Spatial::Path::Strip_Drive_Root: drop the slash before a drive letter
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> &str` MUST drop one leading `/` when `<Text>` starts with
//!   the URI drive form `/X:` (ASCII letter `X`), and return `<Text>`
//!   otherwise.
//!
//! ## Limits
//!
//! - Borrows the input; strips only the root slash, never the drive or path.

/// Drops the leading `/` of a URI drive root (`/C:/...` -> `C:/...`).
pub fn Fn(Text:&str) -> &str {

	match super::Drive_End::Fn(Text) {
		Some(_) => &Text[1..],

		None => Text,
	}
}
