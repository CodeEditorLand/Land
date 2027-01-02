//! # Eliminate::Stage::TypeScript::Promotion: the exported functions a rewrite promoted to async
//!
//! ## Contract
//!
//! - `Fn(Original:&str, Transformed:&str, FilePath:&str) -> Result::ContractResultType<Vec<String>>`:
//!   parse both texts through the shared OXC boundary and return every export
//!   name (a named export, local export specifier alias or `default`) whose
//!   exported function/arrow changed from synchronous to `async`; a same-name
//!   export that was not a synchronous function before is not reported.
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Looks only at the file's own top-level exported functions and arrow/function
//!   variables, including `export default <Binding>` and `export { Binding }`
//!   resolved by local name; re-exports of another module are the propagation
//!   closure's job.
//! - Does not report a function whose export is introduced by the same rewrite.

/// The export names whose exported function became `async`.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` when either text does not parse
/// under the file's language.
pub fn Fn(
	Original: &str,

	Transformed: &str,

	FilePath: &str,
) -> crate::Contract::Result::ContractResultType<Vec<String>> {
	let Before = Collect(Original, FilePath)?;

	let After = Collect(Transformed, FilePath)?;

	let mut Promoted: Vec<String> = Vec::new();

	for Each in &After {
		if !Each.IsFunction || !Each.Async {
			continue;
		}

		let Some(Old) =
			Before.iter().find(|Old| Old.Export == Each.Export)
		else {
			continue;
		};

		if Old.IsFunction && !Old.Async {
			match Promoted.iter().any(|Name| Name == &Each.Export) {
				true => {},

				false => Promoted.push(Each.Export.clone()),
			}
		}
	}

	Ok(Promoted)
}

/// One exported function fact of one module.
struct ExportFact {
	Export: String,

	IsFunction: bool,

	Async: bool,
}

/// One local declaration's function status by name.
struct LocalFact {
	Name: String,

	IsFunction: bool,

	Async: bool,
}

/// Collect the module's exported function facts.
fn Collect(
	Source: &str,

	FilePath: &str,
) -> crate::Contract::Result::ContractResultType<Vec<ExportFact>> {
	let Language =
		crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(FilePath)?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(crate::Contract::Error::ContractErrorEnum::Script {
				Path: FilePath.to_string(),

				Source: Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed)
					.join("; "),
			});
		},
	}

	let Program = Parsed.program;

	let Locals = LocalFacts(&Program);

	let mut Facts: Vec<ExportFact> = Vec::new();

	for Each in &Program.body {
		match Each {
			Statement::ExportDeclaration(Decl) => {
				match &Decl.declaration {
					Declaration::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							Facts.push(ExportFact {
								Export: Id.name.as_str().to_string(),

								IsFunction: true,

								Async: Func.r#async,
							});
						}
					},

					Declaration::VariableDeclaration(Var) => {
						for Declarator in &Var.declarations {
							if let BindingPattern::BindingIdentifier(Id) =
								&Declarator.id
							{
								if let Some(Init) = &Declarator.init {
									if let Some(Async) = FunctionAsync(Init) {
										Facts.push(ExportFact {
											Export: Id.name.as_str().to_string(),

											IsFunction: true,

											Async,
										});
									}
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
						Facts.push(ExportFact {
							Export: "default".to_string(),

							IsFunction: true,

							Async: Func.r#async,
						});
					},

					_ => {
						let Some(Expression) =
							Export.declaration.as_expression()
						else {
							continue;
						};

						match Expression {
							Expression::Identifier(Id) => {
								if let Some(Local) = Locals
									.iter()
									.find(|Each| Each.Name.as_str() == Id.name.as_str())
								{
									if Local.IsFunction {
										Facts.push(ExportFact {
											Export: "default".to_string(),

											IsFunction: true,

											Async: Local.Async,
										});
									}
								}
							},

							_ => {
								if let Some(Async) = FunctionAsync(Expression) {
									Facts.push(ExportFact {
										Export: "default".to_string(),

										IsFunction: true,

										Async,
									});
								}
							},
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

					let Local = match &Specifier.local {
						ModuleExportName::IdentifierReference(Id) => {
							Some(Id.name.as_str())
						},

						ModuleExportName::IdentifierName(Id) => {
							Some(Id.name.as_str())
						},

						_ => None,
					};

					let Some(Local) = Local else { continue };

					let Some(Fact) =
						Locals.iter().find(|Each| Each.Name.as_str() == Local)
					else {
						continue;
					};

					if Fact.IsFunction {
						Facts.push(ExportFact {
							Export: Exported,

							IsFunction: true,

							Async: Fact.Async,
						});
					}
				}
			},

			_ => {},
		}
	}

	Ok(Facts)
}

/// Every top-level local declaration's function status.
fn LocalFacts(Program: &Program<'_>) -> Vec<LocalFact> {
	let mut Locals: Vec<LocalFact> = Vec::new();

	for Each in &Program.body {
		match Each {
			Statement::FunctionDeclaration(Func) => {
				if let Some(Id) = &Func.id {
					PushLocal(&mut Locals, LocalFact {
						Name: Id.name.as_str().to_string(),

						IsFunction: true,

						Async: Func.r#async,
					});
				}
			},

			Statement::VariableDeclaration(Var) => {
				for Declarator in &Var.declarations {
					if let BindingPattern::BindingIdentifier(Id) =
						&Declarator.id
					{
						if let Some(Init) = &Declarator.init {
							match FunctionAsync(Init) {
								Some(Async) => PushLocal(&mut Locals, LocalFact {
									Name: Id.name.as_str().to_string(),

									IsFunction: true,

									Async,
								}),

								None => {},
							}
						}
					}
				}
			},

			Statement::ExportDeclaration(Decl) => {
				match &Decl.declaration {
					Declaration::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							PushLocal(&mut Locals, LocalFact {
								Name: Id.name.as_str().to_string(),

								IsFunction: true,

								Async: Func.r#async,
							});
						}
					},

					Declaration::VariableDeclaration(Var) => {
						for Declarator in &Var.declarations {
							if let BindingPattern::BindingIdentifier(Id) =
								&Declarator.id
							{
								if let Some(Init) = &Declarator.init {
									match FunctionAsync(Init) {
										Some(Async) => PushLocal(&mut Locals, LocalFact {
											Name: Id
												.name
												.as_str()
												.to_string(),

											IsFunction: true,

											Async,
										}),

										None => {},
									}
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
							PushLocal(&mut Locals, LocalFact {
								Name: Id.name.as_str().to_string(),

								IsFunction: true,

								Async: Func.r#async,
							});
						}
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	Locals
}

/// Add one local declaration fact once.
fn PushLocal(Locals: &mut Vec<LocalFact>, Fact: LocalFact) {
	match Locals.iter().any(|Each| Each.Name == Fact.Name) {
		true => {},

		false => Locals.push(Fact),
	}
}

/// The async flag of a function or arrow expression, through transparent wrappers.
fn FunctionAsync(Expression: &Expression<'_>) -> Option<bool> {
	match Expression {
		Expression::ArrowFunctionExpression(Arrow) => Some(Arrow.r#async),

		Expression::FunctionExpression(Func) => Some(Func.r#async),

		Expression::ParenthesizedExpression(Inner) => {
			FunctionAsync(&Inner.expression)
		},

		Expression::TSAsExpression(Inner) => {
			FunctionAsync(&Inner.expression)
		},

		Expression::TSSatisfiesExpression(Inner) => {
			FunctionAsync(&Inner.expression)
		},

		Expression::TSNonNullExpression(Inner) => {
			FunctionAsync(&Inner.expression)
		},

		_ => None,
	}
}

/// The text name of one module export name.
fn ModuleName(Name: &ModuleExportName<'_>) -> Option<String> {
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
	Ast::{
		AstKind,
		ast::{
			BindingPattern, Declaration, ExportDefaultDeclarationKind,
			Expression, ModuleExportName, Program, Statement,
		},
	},
	GetSpan,
};