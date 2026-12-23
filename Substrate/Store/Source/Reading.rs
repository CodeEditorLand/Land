//! # LibraryStore::Reading: one Recurse reading and its digest
//!
//! ## Contract
//!
//! - `Reading` rows `{ Proposal, Placement, Text, Digest }` MUST carry a
//!   non-empty proposal id, placement and reading text, and the digest of the
//!   text.
//! - The first text line MUST be `Proposal|<Proposal>`; a stale digest or a
//!   mismatched header MUST be refused.
//!
//! ## Limits
//!
//! - Stores the reading only; decisions and lifecycle transitions belong to
//!   later families.
//! - The row is self-sealing; a changed reading needs a changed text/digest.

Family! {

	Reading,

	Schema: "Land.Knowledge.Reading/dev",

	Table: Reading,

	Title: "Readings",

	Projection: "readings",

	Field {
		/// The proposal id the reading is for.
		Proposal: String,

		/// The suggested placement.
		Placement: String,

		/// Canonical `Reading::Text` form.
		Text: String,

		/// SHA-256 over `Text`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Proposal.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Proposal.is_empty()

			|| Each.Placement.is_empty()

			|| Each.Text.is_empty()

		{
			return Err(String::from(
				"a reading needs a proposal, placement and text",
			));
		}

		let Header = format!("Proposal|{}", Each.Proposal);

		if Each.Text.lines().next() != Some(Header.as_str()) {
			return Err(format!(
				"reading `{}` text does not start with `{Header}`",

				Each.Proposal
			));
		}

		Operational::Seal::Sealed(
			"reading",

			&Each.Proposal,

			&Each.Digest,

			&Digest_For(Each),
		)?;

		Ok(())
	},

	Message: "every reading names its proposal, placement, text and digest",
}

/// Build one reading row and compute its digest.
pub fn New(Proposal:&str, Placement:&str, Text:&str) -> Type {
	let mut Row = Type {
		Proposal:Proposal.to_string(),

		Placement:Placement.to_string(),

		Text:Text.to_string(),

		Digest:String::new(),
	};

	Row.Digest = Digest_For(&Row);

	Row
}

/// SHA-256 over the reading's canonical text.
pub fn Digest_For(Each:&Type) -> String {
	Composite::Seal::Digest_Of(&Each.Text)
}
