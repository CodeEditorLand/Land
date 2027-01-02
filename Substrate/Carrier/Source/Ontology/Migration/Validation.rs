//! # Carrier::Ontology::Migration::Validation: typed migration manifest laws
//!
//! ## Contract
//!
//! - `Validate_Classification_Group` enforces closed family/category/meta-type
//!   consistency, non-empty roles/capabilities and a non-empty rationale.
//! - `Validate_Status_Compatibility` enforces the status/compatibility
//!   contract: Unclassified is rejected in a published manifest; Reviewed keeps
//!   Unchanged/PreserveExternal; Mapped requires
//!   CanonicalAlias/RenamePropagate/RegenerateProjection/PreserveExternal;
//!   Migrated allows any non-delete contract; Deprecated/Removed require
//!   DeleteSuperseded.
//! - `Validate_Curated_Entry`/`Validate_Curated_Rows`/`Validate_Curated`
//!   enforce non-empty curated identity, canonical name and NewPath pin,
//!   resolved classification groups, typed field transitions, unique IDs and
//!   resolved dependencies over `CuratedEntry` rows; `Validate_Entry` keeps the
//!   transitional legacy shard row law.
//! - `Validate_Join` validates the curated projection, a supplied
//!   `Inventory::Snapshot` and the joined registry (unresolved curated rows
//!   fail unless Removed/Deprecated; derived-only declarations are reported as
//!   inventory-only); `Validate_Entry_Row`/`Validate_Registry` enforce joined
//!   row validity, non-empty registry, complete classification and additive
//!   summary counts; `Validate_Modules` enforces the file-granular legacy
//!   module inventory.
//! - `Validate_Module_Coverage` enforces that every required real module file
//!   has a `ModuleFileRow` and every inventory row under an audited scope names
//!   an existing file, from caller-supplied required, present and scope path
//!   lists.
//!
//! ## Limits
//!
//! - Pure validation functions only; no I/O, no persistence and no generation.

/// Stable position of one family in `TypeFamily::Enum::ALL`.
pub fn Family_Rank(Family: TypeFamily::Enum) -> usize {
	TypeFamily::Enum::ALL.iter().position(|Each| *Each == Family).unwrap_or(0)
}

/// Stable position of one category in `TypeCategory::Enum::ALL`.
pub fn Category_Rank(Category: TypeCategory::Enum) -> usize {
	TypeCategory::Enum::ALL
		.iter()
		.position(|Each| *Each == Category)
		.unwrap_or(0)
}

/// Stable position of one declaration kind in `DeclarationKind::Enum::ALL`.
pub fn Declaration_Rank(Kind: DeclarationKind::Enum) -> usize {
	DeclarationKind::Enum::ALL
		.iter()
		.position(|Each| *Each == Kind)
		.unwrap_or(0)
}

/// Stable position of one compatibility requirement in
/// `CompatibilityRequirement::Enum::ALL`.
pub fn Compatibility_Rank(
	Compatibility: CompatibilityRequirement::Enum,
) -> usize {
	CompatibilityRequirement::Enum::ALL
		.iter()
		.position(|Each| *Each == Compatibility)
		.unwrap_or(0)
}

/// Stable position of one origin in `DeclarationOrigin::Enum::ALL`.
pub fn Origin_Rank(Origin: DeclarationOrigin::Enum) -> usize {
	DeclarationOrigin::Enum::ALL
		.iter()
		.position(|Each| *Each == Origin)
		.unwrap_or(0)
}

/// Validates one migration classification group.
pub fn Validate_Classification_Group(
	Group: &MigrationClassification::Struct,
) -> Result<(), String> {
	if Group.ID.is_empty() {
		return Err(String::from(
			"a migration classification needs a non-empty ID",
		));
	}

	if Group.Category.Family() != Group.Family {
		return Err(format!(
			"classification {} category {} does not belong to family {}",
			Group.ID,
			Group.Category.As_Str(),
			Group.Family.As_Str()
		));
	}

	if Group.MetaType.Family() != Group.Family {
		return Err(format!(
			"classification {} meta-type {} does not belong to family {}",
			Group.ID,
			Group.MetaType.As_Str(),
			Group.Family.As_Str()
		));
	}

	if Group.Roles.is_empty() {
		return Err(format!(
			"classification {} needs at least one role",
			Group.ID
		));
	}

	if Group.Capabilities.is_empty() {
		return Err(format!(
			"classification {} needs at least one capability",
			Group.ID
		));
	}

	if Group.Rationale.is_empty() {
		return Err(format!(
			"classification {} needs a non-empty rationale",
			Group.ID
		));
	}

	Ok(())
}

/// Validates the status/compatibility contract of one manifest row.
pub fn Validate_Status_Compatibility(
	Status: MigrationStatus::Enum,

	Compatibility: CompatibilityRequirement::Enum,
) -> Result<(), String> {
	match Status {
		MigrationStatus::Enum::Unclassified => {
			return Err(String::from(
				"a published migration manifest row must be classified, not Unclassified",
			));
		},

		MigrationStatus::Enum::Reviewed => {
			if !matches!(
				Compatibility,
				CompatibilityRequirement::Enum::Unchanged
					| CompatibilityRequirement::Enum::PreserveExternal
			) {
				return Err(format!(
					"Reviewed row has incompatible compatibility {}",
					Compatibility.As_Str()
				));
			}
		},

		MigrationStatus::Enum::Mapped => {
			if !matches!(
				Compatibility,
				CompatibilityRequirement::Enum::CanonicalAlias
					| CompatibilityRequirement::Enum::RenamePropagate
					| CompatibilityRequirement::Enum::RegenerateProjection
					| CompatibilityRequirement::Enum::PreserveExternal
			) {
				return Err(format!(
					"Mapped row has incompatible compatibility {}",
					Compatibility.As_Str()
				));
			}
		},

		MigrationStatus::Enum::Migrated => {
			if matches!(
				Compatibility,
				CompatibilityRequirement::Enum::DeleteSuperseded
			) {
				return Err(String::from(
					"Migrated row must not require DeleteSuperseded",
				));
			}
		},

		MigrationStatus::Enum::Deprecated | MigrationStatus::Enum::Removed => {
			if !matches!(
				Compatibility,
				CompatibilityRequirement::Enum::DeleteSuperseded
			) {
				return Err(format!(
					"{} row requires DeleteSuperseded, not {}",
					Status.As_Str(),
					Compatibility.As_Str()
				));
			}
		},
	}

	Ok(())
}

/// Validates one typed field transition.
pub fn Validate_Field_Transition(
	Transition: &FieldTransitionRow::Struct,
) -> Result<(), String> {
	if Transition.OldName.is_empty() && Transition.NewName.is_empty() {
		return Err(String::from(
			"a field transition needs an old or new field name",
		));
	}

	if !Transition.OldName.is_empty() && Transition.OldType.is_empty() {
		return Err(format!(
			"field transition {} needs an old type",
			Transition.OldName
		));
	}

	if !Transition.NewName.is_empty() && Transition.NewType.is_empty() {
		return Err(format!(
			"field transition {} needs a new type",
			Transition.NewName
		));
	}

	if Transition.Rationale.is_empty() {
		return Err(format!(
			"field transition {} needs a rationale",
			Transition.NewName
		));
	}

	Ok(())
}

/// Validates one static manifest entry.
pub fn Validate_Entry(Entry: &MigrationEntry::Struct) -> Result<(), String> {
	if Entry.ID.is_empty() {
		return Err(String::from("a migration entry needs a non-empty ID"));
	}

	if Entry.CanonicalName.is_empty() {
		return Err(format!(
			"migration entry {} needs a non-empty CanonicalName",
			Entry.ID
		));
	}

	if Entry.OldPath.is_empty() {
		return Err(format!(
			"migration entry {} needs a non-empty OldPath",
			Entry.ID
		));
	}

	if Entry.NewPath.is_some() && Entry.New_Path().is_empty() {
		return Err(format!(
			"migration entry {} has an empty NewPath",
			Entry.ID
		));
	}

	let Group = Classification::Get(Entry.Classification).ok_or_else(|| {
		format!(
			"migration entry {} references unknown classification {}",
			Entry.ID, Entry.Classification
		)
	})?;

	Validate_Classification_Group(Group)?;

	Validate_Status_Compatibility(Group.Status, Group.Compatibility)?;

	for Each in Entry.Fields {
		Validate_Field_Transition(Each)?;
	}

	for Each in Entry.Dependencies {
		if Each.is_empty() {
			return Err(format!(
				"migration entry {} has an empty dependency name",
				Entry.ID
			));
		}
	}

	Ok(())
}

/// Validates one curated migration row.
pub fn Validate_Curated_Entry(
	Entry: &CuratedEntry::Struct,
) -> Result<(), String> {
	if Entry.ID.is_empty() {
		return Err(String::from("a migration entry needs a non-empty ID"));
	}

	if Entry.CanonicalName.is_empty() {
		return Err(format!(
			"migration entry {} needs a non-empty CanonicalName",
			Entry.ID
		));
	}

	if Entry.NewPath.is_some() && Entry.NewPath.unwrap_or("").is_empty() {
		return Err(format!(
			"migration entry {} has an empty NewPath",
			Entry.ID
		));
	}

	let Group = Classification::Get(Entry.Classification).ok_or_else(|| {
		format!(
			"migration entry {} references unknown classification {}",
			Entry.ID, Entry.Classification
		)
	})?;

	Validate_Classification_Group(Group)?;

	Validate_Status_Compatibility(Group.Status, Group.Compatibility)?;

	for Each in Entry.Fields {
		Validate_Field_Transition(Each)?;
	}

	for Each in Entry.Dependencies {
		if Each.is_empty() {
			return Err(format!(
				"migration entry {} has an empty dependency name",
				Entry.ID
			));
		}
	}

	Ok(())
}

/// Validates one owned registry row.
pub fn Validate_Entry_Row(
	Row: &MigrationEntryRow::Struct,
) -> Result<(), String> {
	if Row.ID.is_empty() {
		return Err(String::from("a migration row needs a non-empty ID"));
	}

	if Row.OldName.is_empty() {
		return Err(format!(
			"migration row {} needs a non-empty OldName",
			Row.ID
		));
	}

	if Row.CanonicalName.is_empty() {
		return Err(format!(
			"migration row {} needs a non-empty CanonicalName",
			Row.ID
		));
	}

	if Row.OldPath.is_empty() {
		return Err(format!(
			"migration row {} needs a non-empty OldPath",
			Row.ID
		));
	}

	if Row.NewPath.is_empty() {
		return Err(format!(
			"migration row {} needs a non-empty NewPath",
			Row.ID
		));
	}

	if Row.Rationale.is_empty() {
		return Err(format!(
			"migration row {} needs a non-empty Rationale",
			Row.ID
		));
	}

	if Row.Category.Family() != Row.Family {
		return Err(format!(
			"migration row {} category {} does not belong to family {}",
			Row.ID,
			Row.Category.As_Str(),
			Row.Family.As_Str()
		));
	}

	if Row.MetaType.Family() != Row.Family {
		return Err(format!(
			"migration row {} meta-type {} does not belong to family {}",
			Row.ID,
			Row.MetaType.As_Str(),
			Row.Family.As_Str()
		));
	}

	if Row.Roles.is_empty() {
		return Err(format!(
			"migration row {} needs at least one role",
			Row.ID
		));
	}

	if Row.Capabilities.is_empty() {
		return Err(format!(
			"migration row {} needs at least one capability",
			Row.ID
		));
	}

	Validate_Status_Compatibility(Row.Status, Row.Compatibility)?;

	for Each in &Row.Fields {
		Validate_Field_Transition(Each)?;
	}

	for Each in &Row.Dependencies {
		if Each.is_empty() {
			return Err(format!(
				"migration row {} has an empty dependency name",
				Row.ID
			));
		}
	}

	Ok(())
}

/// Validates one curated row slice: unique IDs, row validity and resolved
/// dependencies.
pub fn Validate_Curated_Rows(
	Curated: &[CuratedEntry::Struct],
) -> Result<(), String> {
	let mut Seen: bbtree::unsync::BBTreeMap<&'static str, ()> =
		bbtree::unsync::BBTreeMap::new();

	let mut Resolved: bbtree::unsync::BBTreeMap<&'static str, ()> =
		bbtree::unsync::BBTreeMap::new();

	for Name in Manifest::CANONICAL_TARGETS {
		let _ = Resolved.insert(*Name, ());
	}

	for Entry in Curated {
		if Seen.get(&Entry.ID).is_some() {
			return Err(format!(
				"migration entry {} is declared twice",
				Entry.ID
			));
		}

		let _ = Seen.insert(Entry.ID, ());

		Validate_Curated_Entry(Entry)?;

		let _ = Resolved.insert(Entry.Old_Name(), ());

		let _ = Resolved.insert(Entry.CanonicalName, ());
	}

	if Seen.is_empty() {
		return Err(String::from("the migration manifest is empty"));
	}

	for Entry in Curated {
		for Dependency in Entry.Dependencies {
			if Resolved.get(Dependency).is_none() {
				return Err(format!(
					"migration entry {} dependency {} does not resolve to a manifest type or canonical target",
					Entry.ID, Dependency
				));
			}
		}
	}

	Ok(())
}

/// Validates the current curated projection.
pub fn Validate_Curated() -> Result<(), String> {
	let Curated = Manifest::Curated();

	Validate_Curated_Rows(&Curated)
}

/// Validates the curated projection joined with one supplied derived inventory
/// snapshot and the resulting registry laws.
pub fn Validate_Join(
	Snapshot: &Inventory::Snapshot::Struct,
) -> Result<(), String> {
	let Curated = Manifest::Curated();

	Validate_Curated_Rows(&Curated)?;

	let (Registry, _Report) = MigrationRegistry::Join(&Curated, Snapshot)?;

	Validate_Registry(&Registry)?;

	Ok(())
}

/// Validates one registry view: rows, non-empty registry, complete
/// classification, additive summary.
pub fn Validate_Registry(
	Registry: &MigrationRegistry::Struct,
) -> Result<(), String> {
	if Registry.Rows.is_empty() {
		return Err(String::from("the migration registry is empty"));
	}

	for Row in Registry.Rows.values() {
		Validate_Entry_Row(Row)?;
	}

	let Summary = Registry.Summary();

	if !Summary.Additive() {
		return Err(String::from(
			"the migration summary counts are not additive",
		));
	}

	if !Summary.Is_Complete() {
		return Err(String::from(
			"the migration registry carries Unclassified rows",
		));
	}

	Ok(())
}

/// Validates one module inventory file row.
pub fn Validate_Module_File(Row: &ModuleFileRow::Struct) -> Result<(), String> {
	if Row.Path.is_empty() {
		return Err(String::from(
			"a module inventory row needs a non-empty Path",
		));
	}

	if Row.NewPath.is_some() && Row.New_Path().is_empty() {
		return Err(format!(
			"module inventory row {} has an empty NewPath",
			Row.Path
		));
	}

	let Group = Classification::Get(Row.Classification).ok_or_else(|| {
		format!(
			"module inventory row {} references unknown classification {}",
			Row.Path, Row.Classification
		)
	})?;

	Validate_Classification_Group(Group)?;

	Validate_Status_Compatibility(Group.Status, Group.Compatibility)?;

	for Name in Row.Modules {
		if Name.is_empty() {
			return Err(format!(
				"module inventory row {} has an empty inline module name",
				Row.Path
			));
		}
	}

	Ok(())
}

/// Validates the module inventory: unique file paths and valid rows.
pub fn Validate_Modules() -> Result<(), String> {
	let mut Seen: bbtree::unsync::BBTreeMap<&'static str, ()> =
		bbtree::unsync::BBTreeMap::new();

	for Row in Modules::Iter() {
		if Seen.get(&Row.Path).is_some() {
			return Err(format!(
				"module inventory path {} is declared twice",
				Row.Path
			));
		}

		let _ = Seen.insert(Row.Path, ());

		Validate_Module_File(Row)?;
	}

	if Seen.is_empty() {
		return Err(String::from("the module inventory is empty"));
	}

	Ok(())
}

/// Validates module inventory coverage over the audited scopes.
///
/// `Required` lists real module files that must have a `ModuleFileRow`;
/// `Present` lists the `.rs` files on disk under `Scope`; an inventory row
/// whose path starts with a scope prefix but is absent from `Present` is a
/// stale row. Paths are forward-slash relative to the Land root.
pub fn Validate_Module_Coverage(
	Required: &[&str],

	Present: &[&str],

	Scope: &[&str],
) -> Result<(), String> {
	let mut Missing: Vec<&str> = Required
		.iter()
		.copied()
		.filter(|Path| !Modules::Iter().any(|Row| Row.Path == *Path))
		.collect();

	let mut Stale: Vec<&str> = Modules::Iter()
		.map(|Row| Row.Path)
		.filter(|Path| {
			Scope.iter().any(|Prefix| Path.starts_with(*Prefix))
				&& !Present.iter().any(|Each| Each == Path)
		})
		.collect();

	if Missing.is_empty() && Stale.is_empty() {
		return Ok(());
	}

	Missing.sort();

	Stale.sort();

	let mut Problems: Vec<String> = Vec::new();

	if !Missing.is_empty() {
		let Names: Vec<&str> = Missing.iter().take(20).copied().collect();

		Problems.push(format!(
			"{} real module file(s) are missing from the module inventory: {}{}",
			Missing.len(),
			Names.join(", "),
			match Missing.len() > 20 {
				true => ", ...",
				false => "",
			}
		));
	}

	if !Stale.is_empty() {
		let Names: Vec<&str> = Stale.iter().take(20).copied().collect();

		Problems.push(format!(
			"{} module inventory row(s) under audited scope name missing files: {}{}",
			Stale.len(),
			Names.join(", "),
			match Stale.len() > 20 {
				true => ", ...",
				false => "",
			}
		));
	}

	Err(Problems.join("; "))
}

use super::{
	Classification::{self, MigrationClassification},
	Compatibility::CompatibilityRequirement,
	CuratedEntry,
	Entry::{
		DeclarationKind,
		DeclarationOrigin,
		FieldTransitionRow,
		MigrationEntry,
		MigrationEntryRow,
	},
	Inventory,
	Manifest,
	Modules::{self, ModuleFileRow},
	Registry::MigrationRegistry,
	Status::MigrationStatus,
};
use crate::Ontology::Classification::{MetaType, TypeCategory, TypeFamily};
