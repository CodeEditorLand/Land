//! # Hosted::TS::Function: renders one function declaration with inline parameters
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Params>, <Return>, <Body>) -> String`: renders one function
//!   declaration with inline parameters.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one function declaration with inline parameters.
pub fn Fn(
	Name:&str,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("function {Name}({}){Return} {Body}", Params.join(", "))
}
