//! # Syntactic::TypeScript::Machine::Impl::Render: Render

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
use crate::TypeScript::Machine::Apply::Replace::Fn as Replace;
use crate::TypeScript::Machine::Apply::Append::Fn as Append;

impl super::super::super::Struct {
	/// Render every patch through OXC codegen, round-trip it and enter
	/// `Render`.
	///
	/// # Errors
	///
	/// Returns a parse, missing-declaration or round-trip reason.
	pub fn Render(&mut self) -> Result<(), String> {
		if self.State != State::Validate {
			return Err(format!(
				"TypeScript machine: Render is not legal from {:?}",
				self.State
			));
		}

		let mut Output = self.Source.clone();

		for Each in &self.Patches {
			Output = match self.Model.Find(&Each.Name) {
				Some(_) => Replace(&Output, &Each.Name, &Each.Value)?,

				None => Append(&Output, &Each.Name, &Each.Value)?,
			};
		}

		self.Output = Output;

		self.Round_Trip()?;

		self.State = State::Render;

		Ok(())
	}
}
