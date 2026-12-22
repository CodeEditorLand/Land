//! # Hosted::TS::Const: renders const <Name>[: <Type>] = <Value>;
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>, <Value>) -> String`: renders `const <Name>[: <Type>] =
//!   <Value>;`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `const <Name>[: <Type>] = <Value>;`.
pub fn Fn(Name:&str, Type:Option<&str>, Value:&str) -> String {

	let Annotation = Type.map(|Type| format!(": {Type}")).unwrap_or_default();

	let Space = if Value.starts_with('\n') { "" } else { " " };

	format!("const {Name}{Annotation} ={Space}{Value};")
}
