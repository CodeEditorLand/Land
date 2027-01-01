//! # Syntactic::TypeScript::Machine::Impl::Validate: Validate

impl super::super::super::TypeScriptMachine {

	/// Re-check the source and every patch and enter `Validate`.
	///
	/// # Errors
	///
	/// Returns the first collision reason.
	pub fn Validate(&mut self) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Validate is not legal from {:?}",

				self.State
			));
		}

		Model::Source::Collisions::Fn(&self.Model)?;

		Model::Source::Check_All::Fn(&self.Model, &self.Patches)?;

		self.State = State::Validate;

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
