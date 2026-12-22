//! # Hosted::TS::Call_Function: renders a bare function call <Name>(<Args>);, optionally prefixed with return
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Args>, <Return>) -> String`: renders a bare function call
//!   `<Name>(<Args>);`, optionally prefixed with `return `.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a bare function call `<Name>(<Args>);`, optionally prefixed with
/// `return `.
pub fn Fn(Name:&str, Args:&str, Return:bool) -> String {

	let Prefix = if Return { "return " } else { "" };

	format!("{Prefix}{Name}({Args});")
}
