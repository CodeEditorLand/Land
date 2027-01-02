//! # Syntactic::TypeScript::Machine::Impl::Render_Module: render a module without the tsrs gate

impl super::super::super::TypeScriptMachine {
	/// Render one whole module from typed declarations and authored text
	/// sections without the tsrs gate; the caller's write stage validates the
	/// emitted text at its real path.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or malformed-member reason.
	pub fn Render_Module(
		Module: &Model::Module::ModelModule,
	) -> Result<String, String> {
		let Source = Module_Source(Module)?;

		let Allocator = Allocator::default();

		let Parsed = crate::TypeScript::Parse::Fn::Fn(
			&Allocator,
			&Source,
			SourceType::ts(),
		);

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"generated TypeScript does not parse: {Messages}"
			));
		}

		let mut Program = Parsed.program;

		for Each in &Module.Body.Sections {
			match Each {
				Model::Module::Section::ModuleSection::Declaration(
					Declaration,
				) => {
					Apply_Declaration(&mut Program, Declaration, &Allocator)?;
				},

				Model::Module::Section::ModuleSection::Type(Declaration) => {
					Apply_Type_Decl(&mut Program, Declaration, &Allocator)?;
				},

				Model::Module::Section::ModuleSection::Text(_)
				| Model::Module::Section::ModuleSection::Import(_)
				| Model::Module::Section::ModuleSection::Export_All(_)
				| Model::Module::Section::ModuleSection::Export_Types(_)
				| Model::Module::Section::ModuleSection::Ambient(_)
				| Model::Module::Section::ModuleSection::Arrow(_) => {},
			}
		}

		let Code = Render_Program(&Program);

		Validate_Module(&Code, Module)?;

		Ok(Code)
	}
}

use oxc_allocator::Allocator;
use oxc_span::SourceType;

use crate::TypeScript::{
	Machine::{
		Apply::{
			Apply_Declaration::Fn as Apply_Declaration,
			Apply_Type_Decl::Fn as Apply_Type_Decl,
			Validate_Module::Fn as Validate_Module,
		},
		Render::{
			Module_Source::Fn as Module_Source,
			Render_Program::Fn as Render_Program,
		},
	},
	Model,
};
