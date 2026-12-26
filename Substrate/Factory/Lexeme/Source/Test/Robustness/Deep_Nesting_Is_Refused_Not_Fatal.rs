//! # Lexeme::Test::Robustness::Deep_Nesting_Is_Refused_Not_Fatal: deep nesting
//!
//! ## Contract
//!
//! - Deeply nested and unclosed calls return a refusal instead of crashing.

#[test]
fn Fn() {

	let Deep = format!("Texted({}x{}", "(".repeat(300), ")".repeat(300));

	let _ = Expand_Result(&Deep);

	let Unclosed = "Texted(".repeat(300);

	let _ = Expand_Result(&Unclosed);
}

use crate::Test::Support::Expand_Result::Fn as Expand_Result;
