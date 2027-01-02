//! # Carrier::Ontology::Migration::Inventory::Snapshot: one derived source-inventory snapshot
//!
//! ## Contract
//!
//! - `Struct` carries the four typed derived row families (files, modules,
//!   declarations, tests) and exposes typed lookup (`Declaration`,
//!   `Declarations_At`, `Find_Declaration`, `File`) and `Validate` over the
//!   Inventory laws.
//! - The same four families are published by Maintain as the single
//!   `SourceInventory` derived kind in Target/Knowledge.redb; Carrier never
//!   reads Store or Maintain.
//!
//! ## Limits
//!
//! - In-memory snapshot only; no I/O, persistence or generation here.

/// One complete derived source-inventory snapshot.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Derived file rows.
	pub Files: Vec<FileRow::Struct>,

	/// Derived module declaration rows.
	pub Modules: Vec<ModuleRow::Struct>,

	/// Derived declaration rows.
	pub Declarations: Vec<DeclarationRow::Struct>,

	/// Derived test declaration rows.
	pub Tests: Vec<TestRow::Struct>,
}

impl Struct {
	/// Builds an empty snapshot.
	pub fn New() -> Self {
		Self {
			Files: Vec::new(),
			Modules: Vec::new(),
			Declarations: Vec::new(),
			Tests: Vec::new(),
		}
	}

	/// Validates every row and snapshot law through the Inventory validator.
	pub fn Validate(&self) -> Result<(), String> {
		super::Validate::Fn(self)
	}

	/// Looks up one derived declaration by current TypeID.
	pub fn Declaration(&self, TypeID: &str) -> Option<&DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.find(|Each| Each.TypeID.as_str() == TypeID)
	}

	/// Derived declarations whose source path equals `Path`.
	pub fn Declarations_At(&self, Path: &str) -> Vec<&DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Derived declarations in `Path` whose declared name equals `Name`.
	pub fn Find_Declaration(
		&self,
		Path: &str,
		Name: &str,
	) -> Vec<&DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Path.as_str() == Path && Each.Name.as_str() == Name)
			.collect()
	}

	/// Looks up one derived file row by path.
	pub fn File(&self, Path: &str) -> Option<&FileRow::Struct> {
		self.Files.iter().find(|Each| Each.Path.as_str() == Path)
	}
}

use crate::Ontology::Migration::Inventory::FileRow;
use crate::Ontology::Migration::Inventory::DeclarationRow;
use crate::Ontology::Migration::Inventory::ModuleRow;
use crate::Ontology::Migration::Inventory::TestRow;
