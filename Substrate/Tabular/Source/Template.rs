//! # Template: Tabular's local lexeme
//!
//! ## Contract
//!
//! - `S!(...)` resolves the shared Factory shapes; no crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `S`.

L! {
	local S
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Propagate_Error_Context_Through_Shared_Shape_Macro() {
		let Failed: Result<u8, String> = Err(String::from("boom"));

		assert_eq!(S!(Context(Failed, "open")).unwrap_err(), "open: boom");
	}
}

use Lexeme::L;
