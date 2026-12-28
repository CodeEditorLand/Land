//! # Syntactic::TypeScript::Machine::Impl::Diff: Diff

impl super::super::super::Struct {

	/// Compare the rendered text with the source and enter `Diff`.
	///
	/// # Errors
	///
	/// Returns a state refusal.
	pub fn Diff(&mut self) -> Result<bool, String> {
		if self.State != State::Render {
			return Err(format!(
				"TypeScript machine: Diff is not legal from {:?}",

				self.State
			));
		}

		self.Changed = self.Output != self.Source;

		self.State = State::Diff;

		Ok(self.Changed)
	}
}

use std::{collections::BTreeSet, path::Path};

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

use crate::TypeScript::Machine::Contract::State::Enum as State;
