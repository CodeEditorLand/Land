//! # Syntactic::TypeScript::Machine::Impl::Commit: Commit

impl super::super::super::Struct {
	/// Return the commit intent and enter `Commit`, or `Check` in a dry run.
	///
	/// # Errors
	///
	/// Returns a state refusal.
	pub fn Commit(&mut self, DryRun:bool) -> Result<Commit, String> {
		if self.State != State::Diff {
			return Err(format!(
				"TypeScript machine: Commit is not legal from {:?}",
				self.State
			));
		}

		let Changed = self.Changed;

		let Write = Changed && !DryRun;

		self.State = match DryRun {
			true => State::Check,

			false => State::Commit,
		};

		Ok(Commit { Changed, Bytes:self.Output.clone().into_bytes(), Write })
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
use crate::TypeScript::Machine::Contract::Commit::Struct as Commit;
