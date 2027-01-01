//! # Syntactic::TypeScript::Rewrite::Call::String_Argument: one literal call argument

/// Replace the selected call argument with a JavaScript string literal.
///
/// # Errors
///
/// Returns the same structured faults as `Call::Argument::Fn`.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Callee: &str,

	Index: usize,

	Value: &str,
) -> Result<String, Fault> {
	let Replacement = Emit::String::Fn(Value);

	crate::TypeScript::Rewrite::Call::Argument::Fn(
		Source,
		FilePath,
		Callee,
		Index,
		&Replacement,
	)
}

use crate::TypeScript::{Emit, Rewrite::Fault::RewriteFaultEnum as Fault};
