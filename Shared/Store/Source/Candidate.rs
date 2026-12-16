//! # Store::Candidate: a proposal awaiting admission
//!
//! ## What this is
//!
//! `Candidate` rows: `{ Id, Subject, Kind, Phase, Score, Why, Evidence, Gate,
//! Status, Tool, Input, Output }` - a proposal produced by mining or review.
//! `Status: Proposed | Admitted | Refused | Retired`. The product reads only
//! `Admitted`; a proposal without evidence or a gate is refused at write.
//!
//! Declared through `Family!` (`Projection: "candidates"`).

crate::Family! {
	Candidate,
	Schema: "Land.Knowledge.Candidate/dev",
	Table: Candidate,
	Title: "Candidates",
	Projection: "candidates",
	Fields {
		Id: String,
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
	Key: |Each: &Type| Each.Id.clone(),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty()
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
				Each.Id, Each.Status
			));
		}

		Ok(())
	},
	Message: "every candidate names its subject, kind, why, evidence, gate and status",
}

/// The admitted candidates only: the view the product reads. A proposed row
/// is visible to review, never to derivation, emission or the build.
pub fn Admitted(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Status == "Admitted")
		.collect())
}
