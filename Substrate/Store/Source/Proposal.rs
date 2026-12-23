//! # LibraryStore::Proposal: one feature proposal and its digest
//!
//! ## Contract
//!
//! - `Proposal` rows `{ ID, Title, Intent, Owner, Status, Text, Digest }` MUST
//!   carry a valid `Composite::Proposal` text whose fields match the row and
//!   whose digest matches `Text`.
//! - `Status` MUST be `Proposed | Scoped | Decided | Deferred | Retired`.
//! - A row whose text does not parse, whose fields disagree with its text, or
//!   whose digest is stale MUST be refused.
//!
//! ## Limits
//!
//! - Stores the proposal only; Recurse readings, decisions and lifecycle
//!   transitions belong to later families.
//! - The row is self-sealing; a changed proposal needs a changed text/digest.

Family! {

	Proposal,

	Schema: "Land.Knowledge.Proposal/dev",

	Table: Proposal,

	Title: "Proposals",

	Projection: "proposals",

	Field {
		/// Stable proposal id.
		ID: String,

		/// Short human title.
		Title: String,

		/// What the proposal is for.
		Intent: String,

		/// Owning Element or owner namespace.
		Owner: String,

		/// Lifecycle status: Proposed, Scoped, Decided, Deferred or Retired.
		Status: String,

		/// Canonical `Composite::Proposal::Text` form.
		Text: String,

		/// SHA-256 over `Text`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		let Parsed = Composite::Proposal::Proposal::Parse(&Each.Text)?;

		if Parsed.ID != Each.ID
			|| Parsed.Title != Each.Title
			|| Parsed.Intent != Each.Intent
			|| Parsed.Owner != Each.Owner
		{
			return Err(format!(
				"proposal row `{}` fields do not match its text",

				Each.ID
			));
		}

		if !Statuses.contains(&Each.Status.as_str()) {
			return Err(format!(
				"proposal `{}` has unknown status `{}`",

				Each.ID, Each.Status
			));
		}

		Operational::Seal::Sealed(
			"proposal",

			&Each.ID,

			&Each.Digest,

			&Parsed.Digest,
		)?;

		Ok(())
	},

	Message: "every proposal names its id, title, intent, owner, status, text and digest",
}

/// The allowed proposal lifecycle statuses.
pub const Statuses:&[&str] =
	&["Proposed", "Scoped", "Decided", "Deferred", "Retired"];

/// The store row for one pure proposal, starting at `Proposed`.
pub fn From_Proposal(Each:&Composite::Proposal::Proposal) -> Type {
	Type {
		ID:Each.ID.clone(),

		Title:Each.Title.clone(),

		Intent:Each.Intent.clone(),

		Owner:Each.Owner.clone(),

		Status:String::from("Proposed"),

		Text:Each.Text(),

		Digest:Each.Digest.clone(),
	}
}

/// The pure proposal behind one store row.
pub fn To_Proposal(
	Each:&Type,
) -> Result<Composite::Proposal::Proposal, String> {
	let Parsed = Composite::Proposal::Proposal::Parse(&Each.Text)?;

	if Parsed.ID != Each.ID
		|| Parsed.Title != Each.Title
		|| Parsed.Intent != Each.Intent
		|| Parsed.Owner != Each.Owner
	{
		return Err(format!(
			"proposal row `{}` fields do not match its text",
			Each.ID
		));
	}

	Ok(Parsed)
}

/// SHA-256 over the proposal's canonical text.
pub fn Digest_For(Each:&Type) -> String {
	Composite::Seal::Digest_Of(&Each.Text)
}
