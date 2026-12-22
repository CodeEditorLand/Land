//! # Hosted::TS::Param_Default: renders one parameter declaration with a default value
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>, <Default>) -> String`: renders one parameter
//!   declaration with a default value.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one parameter declaration with a default value.
pub fn Fn(Name:&str, Type:&str, Default:&str) -> String {

	format!("{Name}: {Type} = {Default}")
}
