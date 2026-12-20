//! # Template: Tabular's local lexeme
//!
//! ## Contract
//!
//! - `S!(...)` resolves the shared Factory shapes; no crate-specific shapes.
//!
//! ## Limits
//!
//! - The shared lexicon owns every atom and shape; this file only names `S`.

use Lexeme::L;

L! {
	local S
}

#[cfg(test)]
mod Tests {
	#[test]
	fn Local_S_Expands_Shared_Shapes() {
		let Failed:Result<u8, String> = Err(String::from("boom"));

		let Fault = S!(Context(Failed, "open")).unwrap_err();

		assert_eq!(Fault, "open: boom");
	}
}
