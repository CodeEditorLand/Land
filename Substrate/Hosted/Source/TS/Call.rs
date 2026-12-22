//! # Hosted::TS::Call: renders a call statement <Target>.<Name>(<Args>);, optionally prefixed with return
//!
//! ## Contract
//!
//! - `Fn(<Target>, <Name>, <Args>, <Return>) -> String`: renders a call
//!   statement `<Target>.<Name>(<Args>);`, optionally prefixed with `return `.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a call statement `<Target>.<Name>(<Args>);`, optionally prefixed
/// with `return `.
pub fn Fn(Target:&str, Name:&str, Args:&str, Return:bool) -> String {

	let Prefix = if Return { "return " } else { "" };

	format!("{Prefix}{Target}.{Name}({Args});")
}
