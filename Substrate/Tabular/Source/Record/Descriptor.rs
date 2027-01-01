//! # Tabular::Record::Descriptor: one record family's canonical Ontology TypeDescriptor row and operational hooks
//!
//! ## Contract
//!
//! - `RecordDescriptor` MUST be hooks-only: the canonical metadata owner is the
//!   `Carrier::TypeDescriptor` Container row (`Type`), projected once from
//!   `Ontology::Build`; `Hooks` carries the operational callbacks (Count, IDs,
//!   Rows, Eval, Consistent) separate from the entity algebra (L11).
//! - Accessors (`Name`, `Schema`, `Table_Name`, `Subject`, `Shard`, `Reads`,
//!   `Message`, `Title`, `Projection`, `Visibility`, `Event`, `Field`, `Check`,
//!   `Key_Mode`) MUST read from the canonical `TypeDescriptor` typed fields and
//!   facets; no parallel stringly metadata fields exist.
//! - `Key_Mode` MUST be `Full`, `Summary` or `None` and drive `Key::Collect`.
//!
//! ## Limits
//!
//! - Data and hooks only; `Family!` and the generic engine stay in
//!   `Store::Foundation::Family`.
//! - Functions take `&Path` and return rows/ids/checks; no second declaration.

pub mod Key_Mode;

pub mod Ontology;

/// Operational hooks of one record family (L11: operations separate from the
/// descriptor row).
#[derive(Clone, Copy)]
pub struct Hooks {
	/// Number of rows the family currently holds.
	pub Count: fn(&Path) -> Result<usize, String>,

	/// The keys the family contributes to `Key::Collect`.
	pub IDs: fn(&Path) -> Result<Vec<String>, String>,

	/// The rows as JSON values, for the generic `Model::Family` renderer.
	pub Rows: fn(&Path) -> Result<Vec<serde_json::Value>, String>,

	/// One row formatted as `Family key field=value ...`, for `Eval`.
	pub Eval: fn(&Path, &str) -> Result<Option<String>, String>,

	/// Every row that fails validation, as `(subject, reason)`.
	pub Consistent: fn(&Path) -> Result<Vec<(String, String)>, String>,
}

/// One family's declaration: canonical Ontology TypeDescriptor row plus
/// operational hooks.
pub struct RecordDescriptor {
	/// Canonical Ontology TypeDescriptor Container row (the one metadata
	/// owner).
	pub Type: Carrier::TypeDescriptor,

	/// Operational storage handle: the redb table the family rows live in.
	pub Table: redb::TableDefinition<'static, &'static str, &'static [u8]>,

	/// Operational hooks (Count, IDs, Rows, Eval, Consistent).
	pub Hooks: Hooks,
}

impl RecordDescriptor {
	/// Builds one family declaration from its canonical TypeDescriptor, table
	/// handle and hooks.
	pub fn New(
		Type: Carrier::TypeDescriptor,

		Table: redb::TableDefinition<'static, &'static str, &'static [u8]>,

		Hooks: Hooks,
	) -> Self {
		Self { Type, Table, Hooks }
	}

	/// The canonical Ontology TypeDescriptor Container row.
	pub fn TypeDescriptor(&self) -> Carrier::TypeDescriptor {
		self.Type.clone()
	}

	/// One typed facet value from the canonical Ontology projection.
	pub fn Facet_Value(
		&self,

		Facet: Carrier::NoticeFacet::Enum,

		Name: &str,
	) -> Option<String> {
		self.Type
			.Facet_Of(Facet)
			.filter(|Each| Each.Body.Name == Name)
			.map(|Each| Each.Body.Value.clone())
	}

	/// Family name read from the canonical descriptor body.
	pub fn Name(&self) -> String { self.Type.Body.Name.clone() }

	/// Record schema id read from the canonical Ontology Metadata facet.
	pub fn Schema(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Metadata, "Schema")
			.unwrap_or_else(|| self.Type.Body.Source.clone())
	}

	/// Table name read from the canonical Ontology Buffer facet.
	pub fn Table_Name(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Buffer, "Table")
			.unwrap_or_default()
	}

	/// Owning crate path label read from the canonical descriptor body.
	pub fn Subject(&self) -> String { self.Type.Body.Module.clone() }

	/// Knowledge shard label read from the canonical Ontology Observation
	/// facet.
	pub fn Shard(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Observation, "Shard")
			.unwrap_or_default()
	}

	/// Tables the check reads, from the canonical Ontology Composition facet.
	pub fn Reads(&self) -> Vec<String> {
		match self.Facet_Value(Carrier::NoticeFacet::Enum::Composition, "Reads")
		{
			Some(Value) if !Value.is_empty() => {
				Value.split(',').map(|Each| Each.to_string()).collect()
			},

			_ => Vec::new(),
		}
	}

	/// Consistent-check message from the canonical Ontology Diagnostics facet.
	pub fn Message(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Diagnostics, "Message")
			.unwrap_or_default()
	}

	/// Projection title from the canonical Ontology Presentation facet.
	pub fn Title(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Presentation, "Title")
			.unwrap_or_else(|| self.Type.Body.Name.clone())
	}

	/// Projection stem from the canonical Ontology Knowledge facet, when
	/// declared.
	pub fn Projection(&self) -> Option<String> {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Knowledge, "Projection")
			.filter(|Each| !Each.is_empty())
	}

	/// Visibility from the canonical Ontology Security facet.
	pub fn Visibility(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Security, "Visibility")
			.unwrap_or_else(|| String::from("Public"))
	}

	/// Event flag from the canonical Ontology Lifecycle facet.
	pub fn Event(&self) -> bool {
		self.Facet_Value(Carrier::NoticeFacet::Enum::Lifecycle, "Event")
			.as_deref()
			== Some("Event")
	}

	/// Declared field names read from the canonical Ontology typed fields.
	pub fn Field(&self) -> Vec<String> {
		self.Type.Body.Fields.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// Check id from the canonical Ontology TestEvidence facet.
	pub fn Check(&self) -> String {
		self.Facet_Value(Carrier::NoticeFacet::Enum::TestEvidence, "Check")
			.unwrap_or_default()
	}

	/// Key mode from the canonical Ontology Audit facet.
	pub fn Key_Mode(&self) -> Key_Mode::DescriptorKey_Mode {
		match self
			.Facet_Value(Carrier::NoticeFacet::Enum::Audit, "KeyMode")
			.as_deref()
		{
			Some("Summary") => Key_Mode::DescriptorKey_Mode::Summary,

			Some("None") => Key_Mode::DescriptorKey_Mode::None,

			_ => Key_Mode::DescriptorKey_Mode::Full,
		}
	}
}

use std::path::Path;

use redb::TableDefinition;
