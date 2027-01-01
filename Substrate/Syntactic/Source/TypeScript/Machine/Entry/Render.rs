//! # Syntactic::TypeScript::Machine::Entry::Render: Render

/// Read, compose, validate, render and diff one module without the tsrs gate;
/// the caller's write stage validates the emitted text at its real path.
///
/// # Errors
///
/// Returns the first read, collision, render or round-trip refusal.
pub fn Fn(
	Source: &str,

	Patches: &[(String, Model::Value::ModelValueEnum)],
) -> Result<String, String> {
	let mut Machine = Machine::Read(Source)?;

	for (Name, Value) in Patches {
		Machine.Compose(Name, Value.clone())?;
	}

	Machine.Validate()?;

	Machine.Render()?;

	Machine.Diff()?;

	Ok(Machine.Output)
}

use crate::TypeScript::{Machine::TypeScriptMachine as Machine, Model};
