//! # Lexeme::Test::Support::Expand: expand one source, panicking on refusal
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> String` expands `<Source>` and panics when it refuses.

/// Expand one source, panicking on refusal.
pub fn Fn(Source:&str) -> String {

	super::Expand_Result::Fn(Source).expect("emits")
}
