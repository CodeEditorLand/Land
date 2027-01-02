//! # Eliminate::Stage::TypeScript::Propagate::Plan::Fn: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Fn` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// Propagate every promoted export across the supplied workspace modules.
pub fn Fn(
	Modules: &[super::super::Module::ModuleRow],

	Promotions: &[PromotionRow],

	Aliases: &[super::super::Alias::Rule],
) -> Outcome {
	let mut Texts: bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let mut Keys: Vec<String> = Vec::new();

	for Each in Modules {
		let Key = super::super::Alias::Normalize(&Each.Path);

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

	let mut Scans: bbtree::unsync::BBTreeMap<String, super::super::Scan::ModuleScan> =
		bbtree::unsync::BBTreeMap::new();

	for Key in &Keys {
		let Some(Text) = Texts.get(Key.as_str()) else {
			continue;
		};

		if let Some(Scan) = super::super::Scan::Fn(Text, Key) {
			Scans.insert(Key.clone(), Scan);
		}
	}

	let mut Promoted: Vec<ClosureRow> = Vec::new();

	for Each in Promotions {
		let Module = super::super::Alias::Normalize(&Each.Module);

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
				let Some(Target) = super::super::Alias::Resolve(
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
			.map(|Key| super::super::Module::ModuleRow {
				Path: Key.clone(),

				Text: Texts.get(Key.as_str()).cloned().unwrap_or_default(),
			})
			.collect(),
	)
}


use super::PromotionRow::Struct as PromotionRow;
use super::BlockerRow::Struct as BlockerRow;
use super::Outcome::Enum as Outcome;
use super::ClosureRow::Struct as ClosureRow;
use super::Applied::Struct as Applied;
use super::Resolve::Fn as Resolve;
use super::ApplyImport::Fn as ApplyImport;
use super::NamespaceUsed::Fn as NamespaceUsed;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
