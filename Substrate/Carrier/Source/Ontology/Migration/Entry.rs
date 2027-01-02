//! # Carrier::Ontology::Migration::Entry: typed migration manifest rows and field transitions
//!
//! ## Contract
//!
//! - `MigrationEntry::Struct` is the static authored manifest row: stable old
//!   identity `ID` (`Crate::Module::Name`), canonical name, old path, optional
//!   new path override, declaration kind, origin, classification group id,
//!   typed dependency names and typed `FieldTransitionRow` rows. `&'static
//!   str`/`&'static [..]` only, zero allocation.
//! - `MigrationEntryRow::Struct` is the owned registry row keyed by `TypeID`;
//!   it carries old_name, canonical_name, family/category/meta-type,
//!   roles/capabilities, declaration, origin, old/new path, typed old/new
//!   fields (`Old_Fields`/`New_Fields` projections), compatibility requirement,
//!   dependencies, rationale and status.
//! - Every field is typed (closed enums, `TypeID`, `TypeRole`, `Capability`,
//!   typed rows); no `HashMap<String, String>` and no stringly bag.
//!
//! ## Limits
//!
//! - Declaration and projection only; manifest rows live in `Manifest`,
//!   validation in `Validation`.

// Closed declaration kind of one inventoried first-party type.
crate::Define_Closed_Module!(
	DeclarationKind,
	Default = Struct,
	Struct,
	Enum,
	Trait,
	Alias,
	Interface,
	Class,
	Module
);

// Closed provenance origin of one inventoried declaration.
crate::Define_Closed_Module!(
	DeclarationOrigin,
	Default = Authored,
	Authored,
	Generated,
	Test,
	External
);

// Closed field change kind of one typed field transition.
crate::Define_Closed_Module!(
	FieldChange,
	Default = Renamed,
	Renamed,
	Retyped,
	Replaced,
	Extracted,
	Merged,
	Added,
	Removed,
	Moved,
	AliasTarget
);

/// One typed field transition row: old field and new field with change kind and
/// rationale.
pub mod FieldTransitionRow {
	/// One typed field transition row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
	pub struct Struct {
		/// Old field name (empty for Added).
		pub OldName: &'static str,

		/// Old field type (empty for Added).
		pub OldType: &'static str,

		/// New field name (empty for Removed).
		pub NewName: &'static str,

		/// New field type (empty for Removed).
		pub NewType: &'static str,

		/// Closed field change kind.
		pub Change: super::FieldChange::Enum,

		/// Portable rationale for the transition.
		pub Rationale: &'static str,
	}

	impl Struct {
		/// Whether the transition removes the old field.
		pub fn Is_Removal(&self) -> bool { self.NewName.is_empty() }

		/// Whether the transition adds a new field.
		pub fn Is_Addition(&self) -> bool { self.OldName.is_empty() }
	}
}

/// Transitional legacy authored manifest shard row (zero allocation).
///
/// The curated model is `CuratedEntry::Struct`; this row stays compiled for the
/// existing `Manifest/*` shards until the data batches migrate them and for the
/// pre-migration equality gate.
pub mod MigrationEntry {
	/// One static manifest row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
	pub struct Struct {
		/// Stable old type identity `Crate::Module::Name` (line suffix `#n`
		/// for same-module duplicates).
		pub ID: &'static str,

		/// Canonical target type name.
		pub CanonicalName: &'static str,

		/// Source file path relative to the Land root (forward slashes).
		pub OldPath: &'static str,

		/// Canonical target path when the type moves; `None` keeps OldPath.
		pub NewPath: Option<&'static str>,

		/// Declaration kind.
		pub Declaration: super::DeclarationKind::Enum,

		/// Declaration origin.
		pub Origin: super::DeclarationOrigin::Enum,

		/// Classification group id resolved in `Classification::GROUPS`.
		pub Classification: &'static str,

		/// Typed dependency names (old/canonical type names or canonical
		/// targets).
		pub Dependencies: &'static [&'static str],

		/// Typed field transitions (empty means fields unchanged).
		pub Fields: &'static [super::FieldTransitionRow::Struct],
	}

	impl Struct {
		/// Old declared type name (last `::` segment of `ID`, without duplicate
		/// suffix).
		pub fn Old_Name(&self) -> &'static str {
			let Tail = match self.ID.rfind("::") {
				Some(Index) => &self.ID[Index + 2..],

				None => self.ID,
			};

			match Tail.find('#') {
				Some(Index) => &Tail[..Index],

				None => Tail,
			}
		}

		/// Crate name (first `::` segment of `ID`).
		pub fn Crate_Of(&self) -> &'static str {
			match self.ID.find("::") {
				Some(Index) => &self.ID[..Index],

				None => self.ID,
			}
		}

		/// Owning module path (between crate and type name).
		pub fn Module_Of(&self) -> &'static str {
			match (self.ID.find("::"), self.ID.rfind("::")) {
				(Some(Start), Some(End)) if End > Start => {
					&self.ID[Start + 2..End]
				},

				_ => "",
			}
		}

		/// Canonical target path (`NewPath` when set, otherwise `OldPath`).
		pub fn New_Path(&self) -> &'static str {
			self.NewPath.unwrap_or(self.OldPath)
		}

		/// Whether the canonical name differs from the old name.
		pub fn Is_Renamed(&self) -> bool {
			self.CanonicalName != self.Old_Name()
		}

		/// Old field projections `(name, type)` of the typed transitions.
		pub fn Old_Fields(&self) -> Vec<(&'static str, &'static str)> {
			self.Fields
				.iter()
				.filter(|Each| !Each.OldName.is_empty())
				.map(|Each| (Each.OldName, Each.OldType))
				.collect()
		}

		/// New field projections `(name, type)` of the typed transitions.
		pub fn New_Fields(&self) -> Vec<(&'static str, &'static str)> {
			self.Fields
				.iter()
				.filter(|Each| !Each.NewName.is_empty())
				.map(|Each| (Each.NewName, Each.NewType))
				.collect()
		}

		/// Whether the row records field transitions.
		pub fn Has_Field_Changes(&self) -> bool { !self.Fields.is_empty() }
	}
}

/// Owned migration registry row keyed by `TypeID`.
pub mod MigrationEntryRow {
	/// One owned registry row with full classification and migration metadata.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Struct {
		/// Registry key: stable old type identity (`TypeID` identity space).
		pub ID: super::super::super::Identity::TypeID,

		/// Old declared type name.
		pub OldName: String,

		/// Canonical target type name.
		pub CanonicalName: String,

		/// Closed type family.
		pub Family: super::super::super::Classification::TypeFamily::Enum,

		/// Closed type category.
		pub Category: super::super::super::Classification::TypeCategory::Enum,

		/// Closed meta-type domain.
		pub MetaType: super::super::super::Classification::MetaType::Enum,

		/// Roles the type plays.
		pub Roles: Vec<super::super::super::Classification::TypeRole::Enum>,

		/// Capabilities the type carries.
		pub Capabilities:
			Vec<super::super::super::Capabilities::Capability::Enum>,

		/// Declaration kind.
		pub Declaration: super::DeclarationKind::Enum,

		/// Declaration origin.
		pub Origin: super::DeclarationOrigin::Enum,

		/// Current derived module path inside the owning crate.
		pub Module: String,

		/// Old source path (derived current path).
		pub OldPath: String,

		/// Canonical target path (resolved; equals OldPath when unchanged).
		pub NewPath: String,

		/// Typed field transitions.
		pub Fields: Vec<super::FieldTransitionRow::Struct>,

		/// Compatibility requirement.
		pub Compatibility:
			super::super::Compatibility::CompatibilityRequirement::Enum,

		/// Typed dependency names.
		pub Dependencies: Vec<super::super::super::Identity::TypeID>,

		/// Classification rationale.
		pub Rationale: String,

		/// Migration lifecycle status.
		pub Status: super::super::Status::MigrationStatus::Enum,
	}

	impl Struct {
		/// Whether the canonical name differs from the old name.
		pub fn Is_Renamed(&self) -> bool { self.CanonicalName != self.OldName }

		/// Whether the row records field transitions.
		pub fn Has_Field_Changes(&self) -> bool { !self.Fields.is_empty() }

		/// Old field projections `(name, type)` of the typed transitions.
		pub fn Old_Fields(&self) -> Vec<(&'static str, &'static str)> {
			self.Fields
				.iter()
				.filter(|Each| !Each.OldName.is_empty())
				.map(|Each| (Each.OldName, Each.OldType))
				.collect()
		}

		/// New field projections `(name, type)` of the typed transitions.
		pub fn New_Fields(&self) -> Vec<(&'static str, &'static str)> {
			self.Fields
				.iter()
				.filter(|Each| !Each.NewName.is_empty())
				.map(|Each| (Each.NewName, Each.NewType))
				.collect()
		}

		/// Validates this owned row through the migration validation owner.
		pub fn Validate(&self) -> Result<(), String> {
			super::super::Validation::Validate_Entry_Row(self)
		}
	}
}

impl DeclarationKind::Enum {
	/// Rank in declared order (0..=6).
	pub const fn Rank(self) -> usize {
		match self {
			Self::Struct => 0,

			Self::Enum => 1,

			Self::Trait => 2,

			Self::Alias => 3,

			Self::Interface => 4,

			Self::Class => 5,

			Self::Module => 6,
		}
	}
}

impl DeclarationOrigin::Enum {
	/// Rank in declared order (0..=3).
	pub const fn Rank(self) -> usize {
		match self {
			Self::Authored => 0,

			Self::Generated => 1,

			Self::Test => 2,

			Self::External => 3,
		}
	}
}

impl FieldChange::Enum {
	/// Rank in declared order (0..=8).
	pub const fn Rank(self) -> usize {
		match self {
			Self::Renamed => 0,

			Self::Retyped => 1,

			Self::Replaced => 2,

			Self::Extracted => 3,

			Self::Merged => 4,

			Self::Added => 5,

			Self::Removed => 6,

			Self::Moved => 7,

			Self::AliasTarget => 8,
		}
	}
}

use super::{
	super::{
		Capabilities::Capability,
		Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
	},
	Compatibility::CompatibilityRequirement,
	Status::MigrationStatus,
};
