//! # Hosted::TS::Invoke_Lines: renders a receiver call expression with one argument per line
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Name>, <Args>) -> String`: renders a receiver call
//!   expression with one argument per line.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a receiver call expression with one argument per line.
pub fn Fn(Target:&str, Name:&str, Args:&[String]) -> String {

	format!("{Target}.{Name}({})", Args_Lines(Args))
}

/// Renders one argument list with one argument per line and a trailing comma.
fn Args_Lines(Args:&[String]) -> String {

	if Args.is_empty() {
		return String::new();
	}

	format!("\n\t{},\n", Args.join(",\n\t"))
}
