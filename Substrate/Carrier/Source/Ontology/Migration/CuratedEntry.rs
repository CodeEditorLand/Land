//! # Carrier::Ontology::Migration::CuratedEntry: curated migration metadata row
//!
//! ## Contract
//!
//! - `Struct` is the static curated migration row keyed by the stable legacy
//!   `TypeID`: canonical target name, explicit move/in-progress `NewPath` pin,
//!   classification group id, typed dependency names and typed field
//!   transitions. File paths, declaration kinds, origins and module lists are
//!   derived inventory data supplied through `Inventory::Snapshot`.
//! - `From_Legacy` converts the transitional legacy `MigrationEntry::Struct`
//!   shard rows while the data batches migrate the Manifest shards.
//!
//! ## Limits
//!
//! - Authored metadata only; joining with derived inventory lives in
//!   Registry/Validation and path resolution in Rename.

/// One static curated migration row (zero allocation).
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Hash,
	serde::Serialize,
)]
pub struct Struct {
	/// Stable legacy type identity `Crate::Module::Name` (line suffix `#n`
	/// for same-module duplicates).
	pub ID: &'static str,

	/// Canonical target type name.
	pub CanonicalName: &'static str,

	/// Explicit move/in-progress path pin; `None` keeps the derived inventory
	/// path authoritative.
	pub NewPath: Option<&'static str>,

	/// Classification group id resolved in `Classification::GROUPS`.
	pub Classification: &'static str,

	/// Typed dependency names (old/canonical type names or canonical targets).
	pub Dependencies: &'static [&'static str],

	/// Typed field transitions (empty means fields unchanged).
	pub Fields: &'static [FieldTransitionRow::Struct],
}

impl Struct {
	/// Converts one legacy authored shard row into its curated subset.
	pub fn From_Legacy(Entry: &super::Entry::MigrationEntry::Struct) -> Self {
		Self {
			ID: Entry.ID,
			CanonicalName: Entry.CanonicalName,
			NewPath: Entry.NewPath,
			Classification: Entry.Classification,
			Dependencies: Entry.Dependencies,
			Fields: Entry.Fields,
		}
	}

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

	/// Owning legacy module path (between crate and type name).
	pub fn Module_Of(&self) -> &'static str {
		match (self.ID.find("::"), self.ID.rfind("::")) {
			(Some(Start), Some(End)) if End > Start => {
				&self.ID[Start + 2..End]
			},

			_ => "",
		}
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

use super::Entry::FieldTransitionRow;
