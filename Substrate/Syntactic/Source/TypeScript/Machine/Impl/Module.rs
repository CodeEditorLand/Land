//! # Syntactic::TypeScript::Machine::Impl::Module: Module

impl super::super::super::Struct {
	/// Render one whole module from typed declarations and authored text
	/// sections, parse it with OXC and refuse a diagnostic, a duplicate name or
	/// a malformed interface member, then type-check it through
	/// `Validate::Gate::Fn` with a virtual path for a self-contained module.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or tsrs type-check reason.
	pub fn Module(Module:&Model::Module::Struct) -> Result<String, String> {
		Module_At(Module, Path::new("Element/Generated/TypeScript/Module.ts"))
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

use crate::TypeScript::Machine::Entry::Module::Fn as Module;
use crate::TypeScript::Machine::Entry::Module_At::Fn as Module_At;
use crate::TypeScript::Model as Model;
