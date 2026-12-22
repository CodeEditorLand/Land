//! # Hosted::TS::Signature: renders one call or method signature with an optional return type
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Params>, <Return>) -> String`: renders one call or method
//!   signature with an optional return type.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders one call or method signature with an optional return type.
pub fn Fn(Name:&str, Params:&[String], Return:Option<&str>) -> String {

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("{Name}({}){Return}", Params.join(", "))
}
