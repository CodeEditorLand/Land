//! # Eliminate::Stage::TypeScript::Support::Promote::ExportedNames: one TS promotion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Promote::ExportedNames` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Support::Promote` router; propagation behavior is unchanged.

/// Local symbol to exported name pairs for one module.
pub(super) fn Fn(
	Program: &Program<'_>,

	Scoping: &Syntactic::TypeScript::Oxc::Semantic::Scoping,
) -> Vec<(SymbolId, String)> {
	let mut Names: Vec<(SymbolId, String)> = Vec::new();

	for Each in &Program.body {
		match Each {
			Statement::ExportDeclaration(Decl) => {
				match &Decl.declaration {
					Declaration::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							if let Some(Symbol) = Id.symbol_id.get() {
								PushSymbol(&mut Names, Symbol, Id.name.as_str());
							}
						}
					},

					Declaration::VariableDeclaration(Var) => {
						for Declarator in &Var.declarations {
							if let BindingPattern::BindingIdentifier(Id) =
								&Declarator.id
							{
								if let Some(Symbol) = Id.symbol_id.get() {
									PushSymbol(&mut Names, Symbol, Id.name.as_str());
								}
							}
						}
					},

					_ => {},
				}
			},

			Statement::ExportDefaultDeclaration(Export) => {
				match &Export.declaration {
					ExportDefaultDeclarationKind::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							if let Some(Symbol) = Id.symbol_id.get() {
								PushSymbol(&mut Names, Symbol, "default");
							}
						}
					},

					_ => {
						if let Some(Expression::Identifier(Id)) =
							Export.declaration.as_expression()
						{
							if let Some(ReferenceID) = Id.reference_id.get()
							{
								if let Some(Symbol) = Scoping
									.get_reference(ReferenceID)
									.symbol_id()
								{
									PushSymbol(&mut Names, Symbol, "default");
								}
							}
						}
					},
				}
			},

			Statement::ExportNamedDeclaration(Named) => {
				if Named.export_kind.is_type() {
					continue;
				}

				for Specifier in &Named.specifiers {
					if Specifier.export_kind.is_type() {
						continue;
					}

					let Some(Exported) = ModuleName(&Specifier.exported)
					else {
						continue;
					};

					let Symbol = match &Specifier.local {
						ModuleExportName::IdentifierReference(Id) => {
							Id.reference_id.get().and_then(|ReferenceID| {
								Scoping
									.get_reference(ReferenceID)
									.symbol_id()
							})
						},

						_ => None,
					};

					if let Some(Symbol) = Symbol {
						PushSymbol(&mut Names, Symbol, &Exported);
					}
				}
			},

			_ => {},
		}
	}

	Names
}


use super::Fn::Fn as Fn;
use super::PushSymbol::Fn as PushSymbol;
use super::ModuleName::Fn as ModuleName;


use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{
			BindingPattern, Declaration, ExportDefaultDeclarationKind,
			Expression, ModuleExportName, Program, Statement,
		},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
	Span,
};
