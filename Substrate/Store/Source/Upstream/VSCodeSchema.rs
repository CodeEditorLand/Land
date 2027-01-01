//! # LibraryStore::Upstream::VSCodeSchema: the typed aggregate of the language-feature schema fact
//!
//! ## Contract
//!
//! - `Fact`: the complete derived VS Code language-feature schema as typed
//!   rows: interfaces, methods, exported API functions and declared type names,
//!   plus the presence/count metadata row.
//! - `Read(<Store>) -> Result<Fact, String>`: reads every schema family from
//!   `Target/Knowledge.redb`; a store without the metadata row is refused (the
//!   fact was never published), never replaced by empty tables.
//!
//! ## Limits
//!
//! - Read-only aggregate; Rest publishes the families through
//!   `Fact::Upstream::VSCodeSchema::Write`.
//! - Rows are returned in redb key order, which preserves the declaration index
//!   order of API rows and declared types.

/// The complete typed language-feature schema fact read from the store.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Fact {
	pub Interfaces: Vec<super::VSCodeSchemaInterface::Type>,

	pub Methods: Vec<super::VSCodeSchemaMethod::Type>,

	pub API: Vec<super::VSCodeSchemaAPI::Type>,

	pub Types: Vec<super::VSCodeSchemaType::Type>,

	pub Meta: super::VSCodeSchemaMeta::Type,
}

/// Read the typed language-feature schema fact from the knowledge store.
///
/// # Errors
///
/// Returns a message when the metadata row is absent or any family cannot be
/// read or decoded.
pub fn Read(Store: &std::path::Path) -> Result<Fact, String> {
	let Meta = super::VSCodeSchemaMeta::Read(Store)?;

	let Some(Meta) = Meta.into_iter().next() else {
		return Err(String::from(
			"vscode schema fact is absent from the store (no VSCodeSchemaMeta row); run `Rest Inspect Fact`",
		));
	};

	Ok(Fact {
		Interfaces: super::VSCodeSchemaInterface::Read(Store)?,

		Methods: super::VSCodeSchemaMethod::Read(Store)?,

		API: super::VSCodeSchemaAPI::Read(Store)?,

		Types: super::VSCodeSchemaType::Read(Store)?,

		Meta,
	})
}
