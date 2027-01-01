//! # LibraryStore::Interface::Proposal: one feature proposal and its digest
//!
//! ## Contract
//!
//! - `Proposal` rows `{ ID, Title, Intent, Owner, Status, Text, Digest }` MUST
//!   carry a valid `Composite::Structure::Proposal::Proposal::Struct` text
//!   whose fields match the row and whose digest matches `Text`.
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

	Table: Tabular::Storage::Table::Host::Surface::Proposal::Const,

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

		/// Canonical `Composite::Structure::Proposal::Proposal::Struct::Text` form.
		Text: String,

		/// SHA-256 over `Text`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		let Parsed = Composite::Structure::Proposal::Proposal::Parse::Fn(&Each.Text)?;

		if Parsed.Body.ID != Each.ID
			|| Parsed.Body.Title != Each.Title
			|| Parsed.Body.Intent != Each.Intent
			|| Parsed.Body.Owner != Each.Owner
		{
			return Err(format!(
				"proposal row `{}` fields do not match its text",

				Each.ID
			));
		}

		if !Statuses::Const.contains(&Each.Status.as_str()) {
			return Err(format!(
				"proposal `{}` has unknown status `{}`",

				Each.ID, Each.Status
			));
		}

		Operational::Seal::Sealed::Fn(
			"proposal",

			&Each.ID,

			&Each.Digest,

			&Parsed.Body.Digest,
		)?;

		Ok(())
	},

	Message: "every proposal names its id, title, intent, owner, status, text and digest",
}

#[path = "Proposal/Statuses.rs"]
pub mod Statuses;

#[path = "Proposal/From_Proposal.rs"]
pub mod From_Proposal;

#[path = "Proposal/To_Proposal.rs"]
pub mod To_Proposal;

#[path = "Proposal/Digest_For.rs"]
pub mod Digest_For;
