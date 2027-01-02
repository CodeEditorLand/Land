//! # Eliminate::Stage::TypeScript::Propagate::Scan: one module's import, export and re-export facts
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str) -> Option<ModuleScan>`: parse one module
//!   through the shared OXC boundary and return its value import bindings
//!   (default, named, namespace), explicit re-exports, `export *` rows,
//!   local `export { Local as Name }` rows, `export default <Binding>`, and
//!   every explicit export name; `None` when the module does not parse.
//!
//! ## Limits
//!
//! - No semantic analysis and no resolution; `Plan` resolves specifiers and
//!   promotes bindings.
//! - Type-only imports, type-only exports and import phases are skipped.

/// One value import binding of one module.
pub(super) struct ImportRow {
	pub Source: String,

	pub Imported: String,

	pub Local: String,

	pub Namespace: bool,
}

/// One explicit re-export of one module.
pub(super) struct ReexportRow {
	pub Source: String,

	pub Imported: String,

	pub Exported: String,
}

/// One wildcard or namespace re-export of one module.
pub(super) struct StarRow {
	pub Source: String,

	pub Exported: Option<String>,
}

/// One local `export { Local as Exported }` row.
pub(super) struct LocalExportRow {
	pub Local: String,

	pub Exported: String,
}

/// The import/export facts of one module.
pub(super) struct ModuleScan {
	pub Imports: Vec<ImportRow>,

	pub Reexports: Vec<ReexportRow>,

	pub Stars: Vec<StarRow>,

	pub LocalExports: Vec<LocalExportRow>,

	pub DefaultBinding: Option<String>,

	pub Explicit: Vec<String>,
}

/// Scan one module's import and export declarations.
pub(super) fn Fn(Source: &str, FilePath: &str) -> Option<ModuleScan> {
	let Language =
		crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(FilePath)
			.ok()?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return None,
	}

	let Program = Parsed.program;

	let mut Scan = ModuleScan {
		Imports: Vec::new(),

		Reexports: Vec::new(),

		Stars: Vec::new(),

		LocalExports: Vec::new(),

		DefaultBinding: None,

		Explicit: Vec::new(),
	};

	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(Decl) => {
				match Decl.import_kind.is_type()
					|| Decl.phase.is_some()
				{
					true => continue,

					false => {},
				}

				let Some(SourceName) = Decl.source.value.as_str() else {
					continue;
				};

				let Source = SourceName.to_string();

				let Some(Specifiers) = &Decl.specifiers else {
					continue;
				};

				for Specifier in Specifiers {
					match Specifier {
						ImportDeclarationSpecifier::ImportDefaultSpecifier(
							Default,
						) => {
							Scan.Imports.push(ImportRow {
								Source: Source.clone(),

								Imported: "default".to_string(),

								Local: Default
									.local
									.name
									.as_str()
									.to_string(),

								Namespace: false,
							});
						},

						ImportDeclarationSpecifier::ImportSpecifier(
							Named,
						) => {
							if Named.import_kind.is_type() {
								continue;
							}

							let Some(Imported) =
								ModuleName(&Named.imported)
							else {
								continue;
							};

							Scan.Imports.push(ImportRow {
								Source: Source.clone(),

								Imported,

								Local: Named.local.name.as_str().to_string(),

								Namespace: false,
							});
						},

						ImportDeclarationSpecifier::ImportNamespaceSpecifier(
							Namespace,
						) => {
							Scan.Imports.push(ImportRow {
								Source: Source.clone(),

								Imported: "*".to_string(),

								Local: Namespace
									.local
									.name
									.as_str()
									.to_string(),

								Namespace: true,
							});
						},
					}
				}
			},

			Statement::ExportDeclaration(Decl) => {
				match &Decl.declaration {
					Declaration::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							Scan.Explicit.push(Id.name.as_str().to_string());
						}
					},

					Declaration::VariableDeclaration(Var) => {
						for Declarator in &Var.declarations {
							if let BindingPattern::BindingIdentifier(Id) =
								&Declarator.id
							{
								Scan.Explicit
									.push(Id.name.as_str().to_string());
							}
						}
					},

					_ => {},
				}
			},

			Statement::ExportDefaultDeclaration(Export) => {
				Scan.Explicit.push("default".to_string());

				if let Some(Expression::Identifier(Id)) =
					Export.declaration.as_expression()
				{
					Scan.DefaultBinding = Some(Id.name.as_str().to_string());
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

					let Some(Local) = ModuleName(&Specifier.local) else {
						continue;
					};

					Scan.Explicit.push(Exported.clone());

					Scan.LocalExports.push(LocalExportRow {
						Local,
						Exported,
					});
				}
			},

			Statement::ExportFromDeclaration(Decl) => {
				if Decl.export_kind.is_type() {
					continue;
				}

				let Some(SourceName) = Decl.source.value.as_str() else {
					continue;
				};

				let Source = SourceName.to_string();

				for Specifier in &Decl.specifiers {
					if Specifier.export_kind.is_type() {
						continue;
					}

					let Some(Imported) = ModuleName(&Specifier.local)
					else {
						continue;
					};

					let Some(Exported) = ModuleName(&Specifier.exported)
					else {
						continue;
					};

					Scan.Explicit.push(Exported.clone());

					Scan.Reexports.push(ReexportRow {
						Source: Source.clone(),

						Imported,

						Exported,
					});
				}
			},

			Statement::ExportAllDeclaration(Decl) => {
				if Decl.export_kind.is_type() {
					continue;
				}

				let Some(SourceName) = Decl.source.value.as_str() else {
					continue;
				};

				let Exported = Decl.exported.as_ref().and_then(ModuleName);

				if let Some(Name) = &Exported {
					Scan.Explicit.push(Name.clone());
				}

				Scan.Stars.push(StarRow {
					Source: SourceName.to_string(),

					Exported,
				});
			},

			_ => {},
		}
	}

	Some(Scan)
}

/// The text name of one module export name.
pub(super) fn ModuleName(Name: &ModuleExportName<'_>) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::IdentifierReference(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::StringLiteral(Text) => {
			Some(Text.value.as_str().unwrap_or("").to_string())
		},
	}
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		BindingPattern, Declaration, Expression,
		ImportDeclarationSpecifier, ModuleExportName, Statement,
	},
};