//! # Syntactic::TypeScript::Machine::Entry::Run_At: Run_At

/// Read, compose, validate, render, diff and type-check one module as if it
/// were written at `At`.
///
/// # Errors
///
/// Returns the first read, collision, render, round-trip or tsrs type-check
/// refusal.
pub fn Fn(
	Source: &str,

	Patches: &[(String, Model::Value::ModelValueEnum)],

	At: &Path,
) -> Result<String, String> {
	let Output = super::Render::Fn(Source, Patches)?;

	Validate::Gate::Fn("generated TypeScript", &Output, At)?;

	Ok(Output)
}

use std::path::Path;

use crate::TypeScript::{Model, Validate};
