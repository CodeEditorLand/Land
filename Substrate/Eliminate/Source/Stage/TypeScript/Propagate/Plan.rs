//! # Eliminate::Stage::TypeScript::Propagate::Plan: await and promote cross-file callers of promoted exports
//!
//! ## Contract
//!
//! - `Fn(Modules:&[ModuleRow], Promotions:&[PromotionRow], Aliases:&[Alias::Rule]) -> Outcome`:
//!   build the module text map and import/export scan, compute the re-export
//!   closure of the promoted exports (explicit re-exports, local
//!   `export { Imported as Name }`, `export default Imported`, `export *`),
//!   resolve every importer binding of a closure export across relative,
//!   package-alias and tsconfig-path specifiers, promote that binding through
//!   `Support::Promote::Fn`, and repeat until no caller change and no new
//!   promoted export remains.
//! - `MUST` return `Outcome::Blocked` with concrete `BlockerRow`s naming the
//!   originating `PromotionRow`, the caller module and the reason when a caller
//!   shape cannot become `async` (namespace imports used in a module exposing a
//!   promoted export, `export * as` namespace re-exports, top-level/method/
//!   accessor/constructor/class-field calls, anonymous callbacks, overloads,
//!   variable type annotations, type-position references, non-call value uses,
//!   overlapping edits or an unparseable rewrite).
//! - `MUST` return `Outcome::Updated` only when every promotion propagated or
//!   was refused as a blocker; a `Blocked` outcome leaves no partial result for
//!   the CLI to write (the CLI denies the origin export and re-plans).
//!
//! ## Limits
//!
//! - Text-only and workspace-snapshot based: only supplied module keys resolve;
//!   comments, formatting and import/export declarations are preserved by byte
//!   splices.
//! - A blocker refuses the originating promotion rather than partially editing
//!   its callers; a type declaration that duplicates a promoted signature without
//!   referencing its symbol is not detectable statically here.

/// One promoted export of one normalized module path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionRow {
	/// Normalized module path key.
	pub Module: String,

	/// Export name, `default` or a named export.
	pub Export: String,
}

/// One concrete refusal of a promotion, naming its originating promotion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockerRow {
	/// The promotion that must be refused when this blocker cannot be fixed.
	pub Origin: PromotionRow,

	/// The caller module that could not be updated.
	pub Module: String,

	/// Concrete description of the unsupported caller shape or rewrite refusal.
	pub Reason: String,
}

/// The result of one workspace propagation attempt.
pub enum Outcome {
	/// Every supplied module's final text after caller propagation.
	Updated(Vec<super::Module::ModuleRow>),

	/// The promotions that cannot be propagated, with concrete blockers.
	Blocked(Vec<BlockerRow>),
}

/// One promoted export with the originating promotion that caused it.
#[derive(Clone)]
struct ClosureRow {
	Module: String,

	Export: String,

	Origin: PromotionRow,
}

/// One caller module's textual changes and newly promoted exports.
struct Applied {
	Text: Option<String>,

	Exports: Vec<String>,
}

/// Propagate every promoted export across the supplied workspace modules.
pub fn Fn(
	Modules: &[super::Module::ModuleRow],

	Promotions: &[PromotionRow],

	Aliases: &[super::Alias::Rule],
) -> Outcome {
	let mut Texts: bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let mut Keys: Vec<String> = Vec::new();

	for Each in Modules {
		let Key = super::Alias::Normalize(&Each.Path);

		match Texts.get(Key.as_str()).is_some() {
			true => {},

			false => {
				Texts.insert(Key.clone(), Each.Text.clone());

				Keys.push(Key);
			},
		}
	}

	Keys.sort();

	Keys.dedup();

	let mut Scans: bbtree::unsync::BBTreeMap<String, super::Scan::ModuleScan> =
		bbtree::unsync::BBTreeMap::new();

	for Key in &Keys {
		let Some(Text) = Texts.get(Key.as_str()) else {
			continue;
		};

		if let Some(Scan) = super::Scan::Fn(Text, Key) {
			Scans.insert(Key.clone(), Scan);
		}
	}

	let mut Promoted: Vec<ClosureRow> = Vec::new();

	for Each in Promotions {
		let Module = super::Alias::Normalize(&Each.Module);

		match Promoted.iter().any(|Item| {
			Item.Module.as_str() == Module.as_str()
				&& Item.Export.as_str() == Each.Export.as_str()
		}) {
			true => {},

			false => Promoted.push(ClosureRow {
				Origin: PromotionRow {
					Module: Module.clone(),

					Export: Each.Export.clone(),
				},

				Module,

				Export: Each.Export.clone(),
			}),
		}
	}

	let mut Processed: Vec<(String, String, String, String)> = Vec::new();

	let mut Namespaces: Vec<(String, String)> = Vec::new();

	loop {
		let Closure = match Resolve(
			&Scans,
			&Keys,
			&Texts,
			Aliases,
			&Promoted,
		) {
			Ok(Closure) => Closure,

			Err(Blockers) => return Outcome::Blocked(Blockers),
		};

		let mut Changed = false;

		for ModuleKey in &Keys {
			let Some(Scan) = Scans.get(ModuleKey.as_str()) else {
				continue;
			};

			for Import in &Scan.Imports {
				let Some(Target) = super::Alias::Resolve(
					&Texts,
					Aliases,
					ModuleKey,
					&Import.Source,
				) else {
					continue;
				};

				if Import.Namespace {
					let Some(Entry) = Closure
						.iter()
						.find(|Item| {
							Item.Module.as_str() == Target.as_str()
						})
						.cloned()
					else {
						continue;
					};

					let Key = (ModuleKey.clone(), Import.Local.clone());

					match Namespaces.contains(&Key) {
						true => continue,

						false => Namespaces.push(Key),
					}

					let Some(Text) = Texts.get(ModuleKey.as_str()) else {
						continue;
					};

					match NamespaceUsed(Text, ModuleKey, &Import.Local) {
						Some(true) => {
							return Outcome::Blocked(vec![BlockerRow {
								Origin: Entry.Origin.clone(),

								Module: ModuleKey.clone(),

								Reason: format!(
									"namespace import '{}' of a module exposing promoted export '{}' cannot be updated; replace it with default or named imports first",
									Import.Local, Entry.Export
								),
							}]);
						},

						_ => {},
					}

					continue;
				}

				let Some(Entry) = Closure
					.iter()
					.find(|Item| {
						Item.Module.as_str() == Target.as_str()
							&& Item.Export.as_str()
								== Import.Imported.as_str()
					})
					.cloned()
				else {
					continue;
				};

				let Key = (
					ModuleKey.clone(),
					Import.Source.clone(),
					Import.Imported.clone(),
					Import.Local.clone(),
				);

				match Processed.contains(&Key) {
					true => continue,

					false => Processed.push(Key),
				}

				let Some(Source) = Texts.get(ModuleKey.as_str()).cloned()
				else {
					continue;
				};

				match ApplyImport(
					&Source,
					ModuleKey,
					&Import.Local,
					&Import.Source,
					&Import.Imported,
				) {
					Ok(Applied) => {
						if let Some(Next) = Applied.Text {
							Texts.insert(ModuleKey.clone(), Next);

							Changed = true;
						}

						for Name in Applied.Exports {
							match Promoted.iter().any(|Item| {
								Item.Module.as_str() == ModuleKey.as_str()
									&& Item.Export.as_str()
										== Name.as_str()
							}) {
								true => {},

								false => {
									Promoted.push(ClosureRow {
										Module: ModuleKey.clone(),

										Export: Name,

										Origin: Entry.Origin.clone(),
									});

									Changed = true;
								},
							}
						}
					},

					Err(Why) => {
						return Outcome::Blocked(vec![BlockerRow {
							Origin: Entry.Origin.clone(),

							Module: ModuleKey.clone(),

							Reason: Why,
						}]);
					},
				}
			}
		}

		match Changed {
			true => {},

			false => break,
		}
	}

	Outcome::Updated(
		Keys.iter()
			.map(|Key| super::Module::ModuleRow {
				Path: Key.clone(),

				Text: Texts.get(Key.as_str()).cloned().unwrap_or_default(),
			})
			.collect(),
	)
}

/// Compute the re-export closure of the promoted exports.
fn Resolve(
	Scans: &bbtree::unsync::BBTreeMap<String, super::Scan::ModuleScan>,

	Keys: &[String],

	Texts: &bbtree::unsync::BBTreeMap<String, String>,

	Aliases: &[super::Alias::Rule],

	Promoted: &[ClosureRow],
) -> Result<Vec<ClosureRow>, Vec<BlockerRow>> {
	let mut Closure: Vec<ClosureRow> = Promoted.to_vec();

	loop {
		let mut Changed = false;

		for ModuleKey in Keys {
			let Some(Scan) = Scans.get(ModuleKey.as_str()) else {
				continue;
			};

			for LocalExport in &Scan.LocalExports {
				for Import in &Scan.Imports {
					if Import.Namespace
						|| Import.Local.as_str()
							!= LocalExport.Local.as_str()
					{
						continue;
					}

					let Some(Target) = super::Alias::Resolve(
						Texts,
						Aliases,
						ModuleKey,
						&Import.Source,
					) else {
						continue;
					};

					let Some(Entry) = Closure
						.iter()
						.find(|Item| {
							Item.Module.as_str() == Target.as_str()
								&& Item.Export.as_str()
									== Import.Imported.as_str()
						})
						.cloned()
					else {
						continue;
					};

					match Closure.iter().any(|Item| {
						Item.Module.as_str() == ModuleKey.as_str()
							&& Item.Export.as_str()
								== LocalExport.Exported.as_str()
					}) {
						true => {},

						false => {
							Closure.push(ClosureRow {
								Module: ModuleKey.clone(),

								Export: LocalExport.Exported.clone(),

								Origin: Entry.Origin,
							});

							Changed = true;
						},
					}
				}
			}

			if let Some(Local) = &Scan.DefaultBinding {
				for Import in &Scan.Imports {
					if Import.Namespace
						|| Import.Local.as_str() != Local.as_str()
					{
						continue;
					}

					let Some(Target) = super::Alias::Resolve(
						Texts,
						Aliases,
						ModuleKey,
						&Import.Source,
					) else {
						continue;
					};

					let Some(Entry) = Closure
						.iter()
						.find(|Item| {
							Item.Module.as_str() == Target.as_str()
								&& Item.Export.as_str()
									== Import.Imported.as_str()
						})
						.cloned()
					else {
						continue;
					};

					match Closure.iter().any(|Item| {
						Item.Module.as_str() == ModuleKey.as_str()
							&& Item.Export.as_str() == "default"
					}) {
						true => {},

						false => {
							Closure.push(ClosureRow {
								Module: ModuleKey.clone(),

								Export: "default".to_string(),

								Origin: Entry.Origin,
							});

							Changed = true;
						},
					}
				}
			}

			for Reexport in &Scan.Reexports {
				let Some(Target) = super::Alias::Resolve(
					Texts,
					Aliases,
					ModuleKey,
					&Reexport.Source,
				) else {
					continue;
				};

				let Some(Entry) = Closure
					.iter()
					.find(|Item| {
						Item.Module.as_str() == Target.as_str()
							&& Item.Export.as_str()
								== Reexport.Imported.as_str()
					})
					.cloned()
				else {
					continue;
				};

				match Closure.iter().any(|Item| {
					Item.Module.as_str() == ModuleKey.as_str()
						&& Item.Export.as_str()
							== Reexport.Exported.as_str()
				}) {
					true => {},

					false => {
						Closure.push(ClosureRow {
							Module: ModuleKey.clone(),

							Export: Reexport.Exported.clone(),

							Origin: Entry.Origin,
						});

						Changed = true;
					},
				}
			}

			for Star in &Scan.Stars {
				let Some(Target) = super::Alias::Resolve(
					Texts,
					Aliases,
					ModuleKey,
					&Star.Source,
				) else {
					continue;
				};

				match &Star.Exported {
					Some(Name) => {
						if let Some(Entry) = Closure
							.iter()
							.find(|Item| {
								Item.Module.as_str() == Target.as_str()
							})
							.cloned()
						{
							return Err(vec![BlockerRow {
								Origin: Entry.Origin,

								Module: ModuleKey.clone(),

								Reason: format!(
									"namespace re-export '{}' from '{}' cannot receive async propagation",
									Name, Star.Source
								),
							}]);
						}
					},

					None => {
						let Additions: Vec<ClosureRow> = Closure
							.iter()
							.filter(|Item| {
								Item.Module.as_str() == Target.as_str()
									&& Item.Export.as_str() != "default"
									&& !Scan.Explicit.iter().any(|Name| {
										Name.as_str() == Item.Export.as_str()
									})
							})
							.map(|Item| ClosureRow {
								Module: ModuleKey.clone(),

								Export: Item.Export.clone(),

								Origin: Item.Origin.clone(),
							})
							.collect();

						for Each in Additions {
							match Closure.iter().any(|Item| {
								Item.Module.as_str() == ModuleKey.as_str()
									&& Item.Export.as_str()
										== Each.Export.as_str()
							}) {
								true => {},

								false => {
									Closure.push(Each);

									Changed = true;
								},
							}
						}
					},
				}
			}
		}

		match Changed {
			true => {},

			false => break,
		}
	}

	Ok(Closure)
}

/// Promote one imported binding in its caller module.
fn ApplyImport(
	Source: &str,

	ModulePath: &str,

	Local: &str,

	SourceSpec: &str,

	Imported: &str,
) -> Result<Applied, String> {
	let Language = match crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(
		ModulePath,
	) {
		Ok(Language) => Language,

		Err(_) => {
			return Err(
				"caller module extension is not a script".to_string()
			);
		},
	};

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(
				"caller module does not parse under its extension".to_string()
			);
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Nodes = Semantic.nodes();

	let Symbol = FindImportSymbol(&Program, Local, SourceSpec, Imported)
		.ok_or_else(|| {
			format!(
				"import binding '{}' from '{}' was not found in the caller module",
				Local, SourceSpec
			)
		})?;

	let Promotion = crate::Stage::TypeScript::Support::Promote::Fn(
		Source,
		&Program,
		Nodes,
		&Semantic,
		&[crate::Stage::TypeScript::Support::Promote::Entry::Binding(
			Symbol,
		)],
	);

	if let Some(Why) = Promotion.Blocker {
		return Err(Why);
	}

	if Promotion.Edits.is_empty() {
		return Ok(Applied { Text: None, Exports: Promotion.Exports });
	}

	let Next = crate::Stage::TypeScript::Support::Edit::Apply::Fn(
		Source,
		Promotion.Edits,
	)
	.map_err(|Why| format!("caller edits overlap or refuse: {Why}"))?;

	match crate::Stage::TypeScript::Support::Entry::Parses::Fn(
		&Next, ModulePath,
	) {
		true => Ok(Applied { Text: Some(Next), Exports: Promotion.Exports }),

		false => Err("rewritten caller text does not parse".to_string()),
	}
}

/// Find the local import binding symbol for one default or named import.
fn FindImportSymbol(
	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Local: &str,

	SourceSpec: &str,

	Imported: &str,
) -> Option<SymbolId> {
	for Each in &Program.body {
		let Statement::ImportDeclaration(Decl) = Each else {
			continue;
		};

		if Decl.import_kind.is_type() || Decl.phase.is_some() {
			continue;
		}

		if Decl.source.value.as_str() != Some(SourceSpec) {
			continue;
		}

		let Some(Specifiers) = &Decl.specifiers else {
			continue;
		};

		for Specifier in Specifiers {
			match Specifier {
				ImportDeclarationSpecifier::ImportDefaultSpecifier(
					Default,
				) => {
					if Imported == "default"
						&& Default.local.name.as_str() == Local
					{
						return Default.local.symbol_id.get();
					}
				},

				ImportDeclarationSpecifier::ImportSpecifier(Named) => {
					if Named.import_kind.is_type()
						|| Named.local.name.as_str() != Local
					{
						continue;
					}

					match super::Scan::ModuleName(&Named.imported) {
						Some(Name) if Name == Imported => {
							return Named.local.symbol_id.get();
						},

						_ => {},
					}
				},

				_ => {},
			}
		}
	}

	None
}

/// Whether a namespace import binding is referenced anywhere (value or type).
fn NamespaceUsed(Source: &str, ModulePath: &str, Local: &str) -> Option<bool> {
	let Language = crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(
		ModulePath,
	)
	.ok()?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => return None,
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Scoping = Semantic.scoping();

	for Each in &Program.body {
		let Statement::ImportDeclaration(Decl) = Each else {
			continue;
		};

		if Decl.import_kind.is_type() || Decl.phase.is_some() {
			continue;
		}

		let Some(Specifiers) = &Decl.specifiers else {
			continue;
		};

		for Specifier in Specifiers {
			if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(
				Namespace,
			) = Specifier
			{
				if Namespace.local.name.as_str() != Local {
					continue;
				}

				let Some(Symbol) = Namespace.local.symbol_id.get() else {
					return Some(false);
				};

				return Some(
					!Scoping.get_resolved_reference_ids(Symbol).is_empty(),
				);
			}
		}
	}

	Some(false)
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::Statement,
	Semantic::{SemanticBuilder, SymbolId},
};
