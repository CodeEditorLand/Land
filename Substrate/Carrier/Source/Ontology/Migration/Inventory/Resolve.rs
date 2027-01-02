//! # Carrier::Ontology::Migration::Inventory::Resolve: resolve curated rows against derived declarations
//!
//! ## Contract
//!
//! - `Fn` returns one optional declaration index per curated row: an exact
//!   current `TypeID` match wins; otherwise an explicit `NewPath` pin must
//!   match exactly one declaration in the pinned file by canonical or old name;
//!   an unresolved curated row is allowed only when its classification status
//!   is `Removed` or `Deprecated`. Ambiguous pins and unresolved pins fail.
//! - Unresolved `Removed`/`Deprecated` rows produce `None`; every other
//!   unresolved row is an error.
//!
//! ## Limits
//!
//! - Resolution only; registry row building and inventory-only reporting live in
//!   Registry and Validation.

/// Resolves every curated row against the derived declarations.
pub fn Fn(
	Curated: &[super::super::CuratedEntry::Struct],
	Snapshot: &super::Snapshot::Struct,
) -> Result<Vec<Option<usize>>, String> {
	let mut Resolved: Vec<Option<usize>> = Vec::with_capacity(Curated.len());

	for Entry in Curated {
		let Group = Classification::Get(Entry.Classification).ok_or_else(|| {
			format!(
				"migration entry {} references unknown classification {}",
				Entry.ID, Entry.Classification
			)
		})?;

		let mut Match: Option<usize> = Snapshot
			.Declarations
			.iter()
			.position(|Each| Each.TypeID.as_str() == Entry.ID);

		if Match.is_none() {
			if let Some(Pin) = Entry.NewPath {
				let Candidates: Vec<usize> = Snapshot
					.Declarations
					.iter()
					.enumerate()
					.filter(|Pair| {
						let Each = Pair.1;

						Each.Path.as_str() == Pin
							&& (Each.Name.as_str() == Entry.CanonicalName
								|| Each.Name.as_str() == Entry.Old_Name())
					})
					.map(|(Index, _)| Index)
					.collect();

				if Candidates.len() > 1 {
					return Err(format!(
						"migration entry {} has {} declarations matching NewPath pin `{}`",
						Entry.ID,
						Candidates.len(),
						Pin
					));
				}

				if let Some(Index) = Candidates.first() {
					Match = Some(*Index);
				} else {
					return Err(format!(
						"migration entry {} NewPath pin `{}` does not resolve to a declaration",
						Entry.ID, Pin
					));
				}
			}
		}

		if Match.is_none() {
			let Allowed = matches!(
				Group.Status,
				MigrationStatus::Enum::Removed | MigrationStatus::Enum::Deprecated
			);

			if !Allowed {
				return Err(format!(
					"migration entry {} has no current declaration in the derived inventory",
					Entry.ID
				));
			}
		}

		Resolved.push(Match);
	}

	Ok(Resolved)
}

use crate::Ontology::Migration::{Classification, Status::MigrationStatus};
