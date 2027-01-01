//! # Syntactic::TypeScript::Machine::Impl::Compose: Compose

impl super::super::super::TypeScriptMachine {

	/// Compose one generated declaration into the model.
	///
	/// # Errors
	///
	/// Returns a state, symbol, duplicate or schema collision reason.
	pub fn Compose(
		&mut self,

		Name:&str,

		Value:Model::Value::ModelValueEnum,
	) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Compose is not legal from {:?}",

				self.State
			));
		}

		let Patch = Model::Declare::Patch::New(Model::Declare::Patch::Body {
			Name:Name.to_string(),

			Value,

			Kind:Model::Declare::Kind::DeclareKindEnum::Const,

			Export:true,

			Doc:None,

			Type:None,

			Members:Vec::new(),
		});

		let Earlier:Vec<String> = self
			.Patches
			.iter()
			.map(|Each| Each.Body.Name.clone())
			.collect();

		Model::Source::Check::Fn(&self.Model, &Patch, &Earlier)?;

		self.Patches.push(Patch);

		Ok(())
	}
}

use std::path::Path;

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		Declaration as OxcDeclaration,
		Expression,
		ObjectExpression,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		TSInterfaceBody,
		TSLiteral,
		TSSignature,
		TSTupleElement,
		TSType,
		TSTypeAliasDeclaration,
		TSTypeAnnotation,
		TSTypeName,
		TSTypeOperatorOperator,
		TSTypeParameterInstantiation,
		VariableDeclaration,
	},
	builder::AstBuilder,
};

use oxc_codegen::Codegen;

use oxc_span::{GetSpan, SPAN, SourceType};

use crate::TypeScript::{Machine::Contract::State::ContractStateEnum as State, Model};
