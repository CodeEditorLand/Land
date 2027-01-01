//! # Syntactic::TypeScript::Machine::Entry::Render_Module: Render_Module

/// Render one whole module without the tsrs gate; the caller's write stage
/// validates the emitted text at its real path.
///
/// # Errors
///
/// Returns the first declaration, parse or malformed-member reason.
pub fn Fn(Module: &Model::Module::ModelModule) -> Result<String, String> {
	Machine::Render_Module(Module)
}

use crate::TypeScript::{Machine::TypeScriptMachine as Machine, Model};
