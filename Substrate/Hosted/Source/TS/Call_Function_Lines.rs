//! # Hosted::TS::Call_Function_Lines: renders a bare function call expression with one argument per line
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Args>) -> String`: renders a bare function call expression
//!   with one argument per line.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a bare function call expression with one argument per line.
pub fn Fn(Name:&str, Args:&[String]) -> String {

	format!("{Name}({})", Args_Lines(Args))
}

/// Renders one argument list with one argument per line and a trailing comma.
fn Args_Lines(Args:&[String]) -> String {

	if Args.is_empty() {
		return String::new();
	}

	format!("\n\t{},\n", Args.join(",\n\t"))
}
