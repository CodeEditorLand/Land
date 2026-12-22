//! # LibraryStore::Candidate: a proposal awaiting admission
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

	Table: Candidate,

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

/// Append a `Proposed` candidate (review's write path): id, subject, kind,
/// why, evidence and gate; the status starts at `Proposed`.
pub fn Propose(
	Store:&std::path::Path,

	ID:&str,

	Subject:&str,

	Kind:&str,

	Why:&str,

	Evidence:&[String],

	Gate:&str,
) -> Result<Type, String> {

	let One = Type {
		Evidence:Evidence.to_vec(),

		Gate:Gate.to_string(),

		ID:ID.to_string(),

		Input:String::new(),

		Kind:Kind.to_string(),

		Output:String::new(),

		Phase:String::from("review"),

		Score:0,

		Status:String::from("Proposed"),

		Subject:Subject.to_string(),

		Tool:String::new(),

		Why:Why.to_string(),
	};

	let mut Row = S!(Read(Store) |> Default);

	if Row.iter().any(|Each| Each.ID == One.ID) {
		return Err(format!("candidate `{ID}` already exists"));
	}

	Row.push(One.clone());

	Write(Store, &Row)?;

	Ok(One)
}

/// Admit one candidate with its provenance: the tool that reviewed it and
/// the input/output digests observed at admission. An admitted candidate
/// without provenance is refused by `Candidate_Admitted_Has_Digests`.
pub fn Admit(
	Store:&std::path::Path,

	ID:&str,

	Tool:&str,

	Input:&str,

	Output:&str,
) -> Result<Type, String> {

	if Tool.is_empty() || Input.is_empty() || Output.is_empty() {
		return Err(String::from(
			"admission needs a tool, an input digest and an output digest",
		));
	}

	let mut Row = Read(Store)?;

	let Index =
		S!(Let_Some(Row.iter().position(|Each| Each.ID == ID), Index, {
			return Err(format!("candidate `{ID}` is absent"));
		}));

	Row[Index].Status = String::from("Admitted");

	Row[Index].Tool = Tool.to_string();

	Row[Index].Input = Input.to_string();

	Row[Index].Output = Output.to_string();

	let One = Row[Index].clone();

	Write(Store, &Row)?;

	Ok(One)
}

/// Move one candidate to a new status (`Admitted`, `Refused`, `Retired`);
/// returns the row. Admission is a separate actor's act, recorded here.
pub fn Transition(
	Store:&std::path::Path,

	ID:&str,

	Status:&str,
) -> Result<Type, String> {

	S!(Guard(
		["Proposed", "Admitted", "Refused", "Retired"].contains(&Status),

		format!("unknown candidate status `{Status}`")
	));

	let mut Row = Read(Store)?;

	let Index =
		S!(Let_Some(Row.iter().position(|Each| Each.ID == ID), Index, {
			return Err(format!("candidate `{ID}` is absent"));
		}));

	Row[Index].Status = Status.to_string();

	let One = Row[Index].clone();

	Write(Store, &Row)?;

	Ok(One)
}

/// The admitted candidates only: the view the product reads. A proposed row
/// is visible to review, never to derivation, emission or the build.
pub fn Admitted(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Status == "Admitted")
		.collect())
}
