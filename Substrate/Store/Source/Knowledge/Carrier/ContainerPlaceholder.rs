//! # LibraryStore::Knowledge::ContainerPlaceholder: one persisted typed Placeholder hole
//!
//! ## Contract
//!
//! - `ContainerPlaceholder` rows `{ ID, Placeholder }` MUST record one typed
//!   hole for an expected unresolved Entity through the canonical
//!   `Carrier::PlaceholderFields::Struct` body and its closed
//!   `PlaceholderState`.
//! - `ID` and `Placeholder.Provenance` MUST be non-empty; the body MUST pass
//!   `Carrier::Validate_Placeholder` (slot present, resolved state carries a
//!   resolution identity).
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_placeholders"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - A Placeholder is countable as one Container (1 C) and is never a Link;
//!   gates count unresolved states as Missing or Stub.

Family! {

	ContainerPlaceholder,

	Schema: "Land.Knowledge.ContainerPlaceholder/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerPlaceholder::Const,

	Title: "ContainerPlaceholders",

	Projection: "container_placeholders",

	Field {
		/// Stable placeholder identity.
		ID: String,

		/// Canonical typed placeholder body.
		Placeholder: Carrier::PlaceholderFields::Struct,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Placeholder.Provenance.is_empty() {
			return Err(String::from(
				"a container placeholder needs an id and a provenance",
			));
		}

		Carrier::Validate_Placeholder(&Each.Placeholder)?;

		Ok(())
	},

	Message: "every container placeholder names its id, slot, expected entity, closed state, constraints, origin and provenance",
}

/// Every unresolved placeholder row (Missing, Stub, Unresolved, Deferred or
/// FallbackOnly).
pub fn Unresolved(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Placeholder.State.Is_Unresolved())
		.collect())
}

/// Every placeholder row gates count as Missing or Stub.
pub fn Missing_Or_Stub(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Placeholder.State.Is_Missing_Or_Stub())
		.collect())
}
