//! # LibraryStore::Upstream::Contribution: the typed aggregate view of the contribution fact
//!
//! ## Contract
//!
//! - `Fact`: the complete normalized `Land.VSCodeContributions/1` fact as typed
//!   rows: coverage metadata, extensions, source-declared configuration keys,
//!   views, view containers, context keys, API proposals and workbench modules.
//! - `Read(<Store>) -> Result<Fact, String>`: reads every contribution family
//!   from `Target/Knowledge.redb`; a store without the metadata row is refused
//!   (the fact was never published), never replaced by empty tables.
//! - `Value(<Store>) -> Result<serde_json::Value, String>`: projects the typed
//!   aggregate into the exact `Land.VSCodeContributions/1` object shape for a
//!   consumer that still needs a JSON value at its own typed boundary.
//!
//! ## Limits
//!
//! - Read-only aggregate; Rest publishes the families through
//!   `Fact::Upstream::Contribution::Write`.
//! - Rows are returned in redb key order (extension id, key/module/line,
//!   context key id, proposal id, module path), which is deterministic.

/// The complete typed contribution fact read from the store.
#[derive(Debug, Clone)]
pub struct Fact {
	pub Schema: String,

	pub Scanned: u64,

	pub Skipped: u64,

	pub SkippedDirectories: Vec<String>,

	pub Extensions: Vec<super::ContributionExtension::Type>,

	pub Languages: Vec<super::ContributionLanguage::Type>,

	pub ConfigurationKeys: Vec<super::ContributionConfigurationKey::Type>,

	pub Views: Vec<super::ContributionView::Type>,

	pub ViewContainers: Vec<super::ContributionViewContainer::Type>,

	pub ContextKeys: Vec<super::ContributionContextKey::Type>,

	pub APIProposals: Vec<super::ContributionAPIProposal::Type>,

	pub WorkbenchModules: Vec<super::ContributionWorkbenchModule::Type>,
}

/// Read the typed contribution fact from the knowledge store.
///
/// # Errors
///
/// Returns a message when the metadata row is absent or any family cannot be
/// read or decoded.
pub fn Read(Store: &std::path::Path) -> Result<Fact, String> {
	let Meta = super::ContributionMeta::Read(Store)?;

	let Some(Meta) = Meta.into_iter().next() else {
		return Err(String::from(
			"contribution fact is absent from the store (no ContributionMeta row); run `Rest Inspect Fact`",
		));
	};

	Ok(Fact {
		Schema: Meta.Schema,

		Scanned: Meta.Scanned,

		Skipped: Meta.Skipped,

		SkippedDirectories: Meta.SkippedDirectories,

		Extensions: super::ContributionExtension::Read(Store)?,

		Languages: super::ContributionLanguage::Read(Store)?,

		ConfigurationKeys: super::ContributionConfigurationKey::Read(Store)?,

		Views: super::ContributionView::Read(Store)?,

		ViewContainers: super::ContributionViewContainer::Read(Store)?,

		ContextKeys: super::ContributionContextKey::Read(Store)?,

		APIProposals: super::ContributionAPIProposal::Read(Store)?,

		WorkbenchModules: super::ContributionWorkbenchModule::Read(Store)?,
	})
}

/// Project the typed aggregate to the `Land.VSCodeContributions/1` object
/// shape.
///
/// # Errors
///
/// Returns a message when the fact is absent or cannot be serialized.
pub fn Value(Store: &std::path::Path) -> Result<serde_json::Value, String> {
	let Fact = Read(Store)?;

	let mut Object = serde_json::Map::new();

	Object
		.insert(String::from("Schema"), serde_json::Value::String(Fact.Schema));

	Object.insert(String::from("Scanned"), serde_json::json!(Fact.Scanned));

	Object.insert(String::from("Skipped"), serde_json::json!(Fact.Skipped));

	Object.insert(
		String::from("SkippedDirectories"),
		serde_json::json!(Fact.SkippedDirectories),
	);

	for (Name, Value) in [
		("Extensions", serde_json::json!(Fact.Extensions)),
		("ConfigurationKeys", serde_json::json!(Fact.ConfigurationKeys)),
		("Views", serde_json::json!(Fact.Views)),
		("ViewContainers", serde_json::json!(Fact.ViewContainers)),
		("ContextKeys", serde_json::json!(Fact.ContextKeys)),
		("APIProposals", serde_json::json!(Fact.APIProposals)),
		("WorkbenchModules", serde_json::json!(Fact.WorkbenchModules)),
	] {
		Object.insert(String::from(Name), Value);
	}

	Ok(serde_json::Value::Object(Object))
}
