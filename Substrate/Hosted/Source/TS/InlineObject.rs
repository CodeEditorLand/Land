//! # Hosted::TS::InlineObject: renders an inline object literal { A: 1, B: 2 }
//!
//! ## Contract
//!
//! - `Fn(<Members>) -> String`: renders an inline object literal `{ A: 1, B: 2
//!   }`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an inline object literal `{ A: 1, B: 2 }`.
pub fn Fn(Members:&[String]) -> String {

	if Members.is_empty() {
		"{}".to_string()
	} else {
		format!("{{ {} }}", Members.join(", "))
	}
}
