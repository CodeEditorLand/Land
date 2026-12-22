//! # Hosted::TS::If: renders if (<Condition>) <Then>, optionally followed by else <Else>
//!
//! ## Contract
//!
//! - `Fn(<Condition>, <Then>, <Else>) -> String`: renders `if (<Condition>)
//!   <Then>`, optionally followed by `else <Else>`.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders `if (<Condition>) <Then>`, optionally followed by `else <Else>`.
pub fn Fn(Condition:&str, Then:&str, Else:Option<&str>) -> String {

	let mut Out = format!("if ({Condition}) {Then}");

	if let Some(Else) = Else {
		Out.push_str(&format!(" else {Else}"));
	}

	Out
}
