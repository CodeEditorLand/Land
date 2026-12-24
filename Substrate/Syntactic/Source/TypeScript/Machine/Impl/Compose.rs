//! # Syntactic::TypeScript::Machine::Impl::Compose: Compose

impl super::super::super::Struct {
	/// Compose one generated declaration into the model.
	///
	/// # Errors
	///
	/// Returns a state, symbol, duplicate or schema collision reason.
	pub fn Compose(
		&mut self,

		Name:&str,

		Value:Model::Value::Enum,
	) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Compose is not legal from {:?}",
				self.State
			));
		}

		let Patch = Model::Declare::Patch::Struct {
			Name:Name.to_string(),

			Value,

			Kind:Model::Declare::Kind::Enum::Const,

			Export:true,

			Doc:None,

			Type:None,

			Members:Vec::new(),
		};

		let Earlier:Vec<String> =
			self.Patches.iter().map(|Each| Each.Name.clone()).collect();

		self.Model.Check(&Patch, &Earlier)?;

		self.Patches.push(Patch);

		Ok(())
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
use crate::TypeScript::Model as Model;
