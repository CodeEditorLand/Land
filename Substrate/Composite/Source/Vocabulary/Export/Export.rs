//! # Composite::Vocabulary::Export::Export: Export

/// One Element-agnostic export declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportExport {
	/// Stable identity `Owner/Name`.
	pub ID: String,

	/// The owning Element or owner namespace.
	pub Owner: String,

	/// The dialect name, e.g. `rest.assembly`.
	pub Dialect: String,

	/// The operation within the dialect, e.g. `capability`.
	pub Operation: String,

	/// The contract schema or Composite address.
	pub Schema: String,

	/// The schema version.
	pub Version: String,

	/// Accepted input kinds.
	pub Inputs: Vec<String>,

	/// Emitted output kinds.
	pub Outputs: Vec<String>,

	/// Capabilities required from other owners.
	pub Requires: Vec<String>,

	/// Capabilities provided to other owners.
	pub Provides: Vec<String>,

	/// The declaration site.
	pub Source: String,
}

pub mod Check;

pub mod Check_List;

pub mod Digest;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};
