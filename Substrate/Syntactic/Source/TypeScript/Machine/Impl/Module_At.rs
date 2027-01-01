//! # Syntactic::TypeScript::Machine::Impl::Module_At: Module_At

impl super::super::super::TypeScriptMachine {
	/// Render one whole module and type-check it as if it were written at `At`.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or tsrs type-check reason.
	pub fn Module_At(
		Module: &Model::Module::ModelModule,

		At: &Path,
	) -> Result<String, String> {
		let Code = Self::Render_Module(Module)?;

		Validate::Gate::Fn("generated TypeScript", &Code, At)?;

		Ok(Code)
	}
}

use std::path::Path;

use crate::TypeScript::{Model, Validate};
