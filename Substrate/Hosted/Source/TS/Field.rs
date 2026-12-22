//! # Hosted::TS::Field: renders one interface field, prefixed with readonly  when set
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>, <Readonly>) -> String`: renders one interface field,
//!   prefixed with `readonly ` when set.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one interface field, prefixed with `readonly ` when set.
pub fn Fn(Name:&str, Type:&str, Readonly:bool) -> String {

	let Prefix = if Readonly { "readonly " } else { "" };

	format!("{Prefix}{Name}: {Type};")
}
