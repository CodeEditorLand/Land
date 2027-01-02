//! # Eliminate::Stage::TypeScript::Propagate::Plan::Resolve: one TS propagate plan leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Plan::Resolve` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Eliminate::Stage::TypeScript::Propagate::Plan` router; propagation behavior is unchanged.

/// Compute the re-export closure of the promoted exports.
pub(super) fn Fn(
	Scans: &bbtree::unsync::BBTreeMap<String, super::super::Scan::ModuleScan>,

	Keys: &[String],

	Texts: &bbtree::unsync::BBTreeMap<String, String>,

	Aliases: &[super::super::Alias::Rule],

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

					let Some(Target) = super::super::Alias::Resolve(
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

					let Some(Target) = super::super::Alias::Resolve(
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
				let Some(Target) = super::super::Alias::Resolve(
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
				let Some(Target) = super::super::Alias::Resolve(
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


use super::BlockerRow::Struct as BlockerRow;
use super::ClosureRow::Struct as ClosureRow;
use super::Fn::Fn as Fn;


use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		ImportDeclarationSpecifier, Program, Statement,
	},
	Semantic::{SemanticBuilder, SymbolId},
};
