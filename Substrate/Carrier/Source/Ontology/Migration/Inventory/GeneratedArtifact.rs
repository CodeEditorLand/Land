//! # Carrier::Ontology::Migration::Inventory::GeneratedArtifact: typed generated artifact header/owner view
//!
//! ## Contract
//!
//! - `Struct` is the typed view over the `GeneratedArtifact` fact family rows
//!   of one source file carrying a generated header: `Path`, optional header
//!   `Owner` (producer/generator text), optional `Marker` line, optional
//!   `Source` path and `Regenerate` command lines, `Crate`, `Language`,
//!   `Origin`, `Line` and `Digest`.
//!
//! ## Limits
//!
//! - Derived view only; header extraction lives in Maintain and assembly in
//!   `Inventory::Query`.

/// One typed generated artifact header/owner view.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Artifact source file path.
	pub Path: String,

	/// Declared owner/producer text when the header names one.
	pub Owner: Option<String>,

	/// Header marker line text.
	pub Marker: Option<String>,

	/// Declared source path text when the header names one.
	pub Source: Option<String>,

	/// Declared regeneration command text when the header names one.
	pub Regenerate: Option<String>,

	/// Owning crate name.
	pub Crate: String,

	/// Source language.
	pub Language: Language::Enum,

	/// Declaration origin.
	pub Origin: DeclarationOrigin::Enum,

	/// 1-based header line.
	pub Line: u64,

	/// SHA-256 of the header line span.
	pub Digest: String,
}

use crate::Ontology::Migration::Entry::DeclarationOrigin;
use crate::Ontology::Migration::Inventory::Language;
