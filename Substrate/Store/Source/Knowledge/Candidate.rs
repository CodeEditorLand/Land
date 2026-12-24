//! # LibraryStore::Knowledge::Candidate: a proposal awaiting admission
//!
//! ## Contract
//!
//! - `Candidate` rows `{ ID, Subject, Kind, Phase, Score, Why, Evidence, Gate,
//!   Status, Tool, Input, Output }` MUST record one proposal; `Status` is
//!   `Proposed | Admitted | Refused | Retired`.
//! - The product MUST read only `Admitted`; a proposal without evidence or a
//!   gate MUST be refused at write.
//! - A status outside the four MUST be refused; an admitted candidate without
//!   provenance MUST be refused by `Candidate_Admitted_Has_Digests`.
//!
//! ## Limits
//!
//! - Rows are moved only through the one status owner.
//! - Declaration only; `Family!` derives the typed surface (`Projection:
//!   "candidates"`).

Family! {

	Candidate,

	Schema: "Land.Knowledge.Candidate/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Candidate::Const,

	Title: "Candidates",

	Projection: "candidates",

	Field {
		ID: String,

		Subject: String,

		Kind: String,

		Phase: String,

		Score: i64,

		Why: String,

		Evidence: Vec<String>,

		Gate: String,

		Status: String,

		Tool: String,

		Input: String,

		Output: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Subject.is_empty()

			|| Each.Kind.is_empty()

			|| Each.Why.is_empty()

			|| Each.Evidence.is_empty()

			|| Each.Gate.is_empty()

		{
			return Err(String::from(
				"a candidate needs an id, subject, kind, why, evidence and gate",
			));
		}

		if !["Proposed", "Admitted", "Refused", "Retired"]
			.contains(&Each.Status.as_str())

		{
			return Err(format!(
				"candidate `{}` has unknown status `{}`",

				Each.ID, Each.Status
			));
		}

		Ok(())
	},

	Message: "every candidate names its subject, kind, why, evidence, gate and status",
}

#[path = "Candidate/Propose.rs"]
pub mod Propose;

#[path = "Candidate/Admit.rs"]
pub mod Admit;

#[path = "Candidate/Transition.rs"]
pub mod Transition;

#[path = "Candidate/Admitted.rs"]
pub mod Admitted;

