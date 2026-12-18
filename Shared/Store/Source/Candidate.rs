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
//!
//! ## Why it exists
//!
//! The row shape, table and projection are declared once here; `Family!`
//! derives the typed read/write surface, and the status transition is one
//! owner (`Candidate` rows are moved only through it).
//!
//! ## What it refuses
//!
//! - A status outside `Proposed | Admitted | Refused | Retired`: refused at
//!   write.
//! - An admitted candidate without provenance: refused by
//!   `Candidate_Admitted_Has_Digests`.

Family! {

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

/// Append a `Proposed` candidate (review's write path): id, subject, kind,
/// why, evidence and gate; the status starts at `Proposed`.
pub fn Propose(
	Store:&std::path::Path,

	Id:&str,

	Subject:&str,

	Kind:&str,

	Why:&str,

	Evidence:&[String],

	Gate:&str,
) -> Result<Type, String> {
	let One = Type {
		Id:Id.to_string(),

		Subject:Subject.to_string(),

		Kind:Kind.to_string(),

		Phase:String::from("review"),

		Score:0,

		Why:Why.to_string(),

		Evidence:Evidence.to_vec(),

		Gate:Gate.to_string(),

		Status:String::from("Proposed"),

		Tool:String::new(),

		Input:String::new(),

		Output:String::new(),
	};

	let mut Rows = S!(Read(Store) |> Default);

	if Rows.iter().any(|Each| Each.Id == One.Id) {
		return Err(format!("candidate `{Id}` already exists"));
	}

	Rows.push(One.clone());

	Write(Store, &Rows)?;

	Ok(One)
}

/// Admit one candidate with its provenance: the tool that reviewed it and
/// the input/output digests observed at admission. An admitted candidate
/// without provenance is refused by `Candidate_Admitted_Has_Digests`.
pub fn Admit(
	Store:&std::path::Path,

	Id:&str,

	Tool:&str,

	Input:&str,

	Output:&str,
) -> Result<Type, String> {
	if Tool.is_empty() || Input.is_empty() || Output.is_empty() {
		return Err(String::from(
			"admission needs a tool, an input digest and an output digest",
		));
	}

	let mut Rows = Read(Store)?;

	let Index = S!(Let_Some(Rows.iter().position(|Each| Each.Id == Id), Index, {
		return Err(format!("candidate `{Id}` is absent"));
	}));

	Rows[Index].Status = String::from("Admitted");

	Rows[Index].Tool = Tool.to_string();

	Rows[Index].Input = Input.to_string();

	Rows[Index].Output = Output.to_string();

	let One = Rows[Index].clone();

	Write(Store, &Rows)?;

	Ok(One)
}

/// Move one candidate to a new status (`Admitted`, `Refused`, `Retired`);
/// returns the row. Admission is a separate actor's act, recorded here.
pub fn Transition(
	Store:&std::path::Path,

	Id:&str,

	Status:&str,
) -> Result<Type, String> {
	S!(Guard(
		["Proposed", "Admitted", "Refused", "Retired"].contains(&Status),
		format!("unknown candidate status `{Status}`")
	));

	let mut Rows = Read(Store)?;

	let Index = S!(Let_Some(Rows.iter().position(|Each| Each.Id == Id), Index, {
		return Err(format!("candidate `{Id}` is absent"));
	}));

	Rows[Index].Status = Status.to_string();

	let One = Rows[Index].clone();

	Write(Store, &Rows)?;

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
