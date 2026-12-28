//! # Kernel::Refusal::Text: render `<Kind>: <Detail>`
//!
//! ## Contract
//!
//! - `Struct::Text(&self) -> String`: renders `<Kind>: <Detail>` (lowercase
//!   kind name, colon, space).
//!
//! ## Limits
//!
//! - No nested causes, error codes or extra formatting.

impl Struct {

	/// Render the refusal as `<Kind>: <Detail>`.
	pub fn Text(&self) -> String {
		format!("{}: {}", self.Kind.Name(), self.Detail)
	}
}

use super::Struct;
