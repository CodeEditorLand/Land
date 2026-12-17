//! # Store::Export: one step of the export operating procedure
//!
//! ## What this is
//!
//! `Export` rows: `{ Id, Profile, Input, Digest, Command, Gate, Outcome,
//! Receipt }` - one step record for each hook of the `Procedure/Export` port:
//! what it ran over, what it produced, which gate judged it and how it settled.
//!
//! `Plan` derives the steps from the port's own hook list: one `Pending` step
//! per hook in port order, excluding the terminal `retire`, each carrying a
//! digest over `profile|input|hook`. `Plan_Digest` seals the whole plan as a
//! digest over each step's `Id|Profile|Digest` joined by `;`.
//!
//! ## Why it exists
//!
//! The export procedure is a lifecycle port plus per-hook step records, not a
//! hand-ordered transaction. Each hook writes one row naming its input, digest,
//! command, gate and outcome, so the procedure can be read, verified and
//! re-run from the store instead of from a caller's local variables.
//!
//! ## What it refuses
//!
//! - A step without an id or profile: refused at write.
//! - An outcome outside `Pending`, `Ran`, `Refused` or `Settled`: refused at
//!   write, naming the outcome.
//! - `Plan` without a profile: refused, a plan needs one.
//! - `Plan` on a port whose hooks are only `retire`: refused, naming the port.

Family! {

	Export,

	Schema: "Land.Knowledge.Export/dev",

	Table: Export,

	Title: "Exports",

	Projection: "exports",

	Fields {
		Id: String,

		Profile: String,

		Input: String,

		Digest: String,

		Command: String,

		Gate: String,

		Outcome: String,

		Receipt: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Profile.is_empty() {
			return Err(String::from(
				"an export step needs an id and a profile",
			));
		}

		match Each.Outcome.as_str() {
			"Pending" | "Ran" | "Refused" | "Settled" => Ok(()),

			Other => Err(format!(
				"export step `{}` has unknown outcome `{Other}`",
				Each.Id
			)),
		}
	},

	Message: "every Export step names its id, profile, input, digest, command, gate, outcome and receipt",
}

/// Derive the export plan from the port's hooks: one `Pending` step per hook
/// in port order, excluding the terminal `retire`.
///
/// ## Why this exists
///
/// The port declares the procedure's hooks; the plan turns them into the step
/// rows the procedure will run, each carrying a digest over its profile, input
/// and hook so a changed profile or input changes the step identity. Deriving
/// the plan from the port keeps the step list and the hook list from drifting.
///
/// ## What it refuses
///
/// - An empty profile: refused, a plan needs a profile.
/// - A port with no hooks left after excluding `retire`: refused, naming the
///   port.
pub fn Plan(
	Port:&crate::Port::Type,
	Profile:&str,
	Input:&str,
) -> Result<Vec<Type>, String> {
	if Profile.is_empty() {
		return Err(String::from("an export plan needs a profile"));
	}

	let Steps:Vec<Type> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.map(|Hook| {
			Type {
				Id:format!("export/{Hook}"),

				Profile:Profile.to_string(),

				Input:Input.to_string(),

				Digest:crate::Model::Digest_Of(&format!(
					"{Profile}|{Input}|{Hook}"
				)),

				Command:String::new(),

				Gate:String::new(),

				Outcome:String::from("Pending"),

				Receipt:String::new(),
			}
		})
		.collect();

	if Steps.is_empty() {
		return Err(format!("port `{}` declares no steps", Port.Id));
	}

	Ok(Steps)
}

/// The digest of a whole plan: `Model::Digest_Of` over each step's
/// `Id|Profile|Digest` joined by `;`.
pub fn Plan_Digest(Steps:&[Type]) -> String {
	crate::Model::Digest_Of(
		&Steps
			.iter()
			.map(|Each| format!("{}|{}|{}", Each.Id, Each.Profile, Each.Digest))
			.collect::<Vec<_>>()
			.join(";"),
	)
}
