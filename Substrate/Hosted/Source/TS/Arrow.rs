//! # Hosted::TS::Arrow: renders an arrow function expression with an optional type-parameter list and return type
//!
//! ## Contract
//!
//! - `Fn(<TypeParams>, <Params>, <Return>, <Body>) -> String`: renders an arrow
//!   function expression with an optional type-parameter list and return type.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders an arrow function expression with an optional type-parameter list
/// and return type.
pub fn Fn(
	TypeParams:Option<&str>,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {

	let Generic =
		TypeParams.map(|Each| format!("<{Each}>")).unwrap_or_default();

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("{Generic}({}){Return} => {Body}", Params.join(", "))
}
