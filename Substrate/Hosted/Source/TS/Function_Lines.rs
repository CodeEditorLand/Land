//! # Hosted::TS::Function_Lines: renders one function declaration with one parameter per line and a trailing comma
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Params>, <Return>, <Body>) -> String`: renders one function
//!   declaration with one parameter per line and a trailing comma.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one function declaration with one parameter per line and a trailing
/// comma.
pub fn Fn(
	Name:&str,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {

	let Params = match Params.is_empty() {
		true => String::from("()"),

		false => format!("(\n\t{},\n)", Params.join(",\n\t")),
	};

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("function {Name}{Params}{Return} {Body}")
}
