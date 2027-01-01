//! # Factory::Test::Support::Compact: strip whitespace from token text
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String` removes every whitespace character so token-stream
//!   spelling differences do not make semantic assertions brittle.

/// Strip whitespace so token-stream spelling differences do not make the
/// semantic assertions brittle.
pub fn Fn(Text:&str) -> String {

	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}
