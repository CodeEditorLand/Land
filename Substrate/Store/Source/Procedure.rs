//! # LibraryStore::Procedure: the pure machinery every operating procedure shares
//!
//! ## Contract
//!
//! - `Plan` MUST derive one `Pending` step per non-retire hook in port order
//!   with digest over `profile|input|hook`; `Plan_Digest` MUST seal
//!   `ID|Profile|Digest` sorted and joined by `;`.
//! - `Advance` MUST move `Pending -> Ran|Refused` or `Ran -> Settled`,
//!   recording digest, command, gate and receipt; `Export_Handlers` MUST name
//!   every non-retire hook of `Procedure/Export`.
//! - `Settle` MUST settle only a fully `Ran` plan with one receipt id;
//!   `Receipt` MUST derive output as plan digest, revision as input, rule as
//!   procedure id, element `Maintain`, verdict `admitted`.
//! - Empty profile/plan, retire-only port, unknown hook/outcome/transition,
//!   missing digest, empty receipt id or wrong prefix, or any unsettled step
//!   MUST be refused naming the step.
//!
//! ## Limits
//!
//! - Plan, transition and receipt are functions of rows; every procedure shares
//!   this machinery.
//! - A runner supplies only per-hook handlers.

/// Derive a procedure plan from the port's hooks: one `Pending` step per hook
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
) -> Result<Vec<crate::Step::Type>, String> {

	if Profile.is_empty() {
		return Err(String::from("a procedure plan needs a profile"));
	}

	let Steps:Vec<crate::Step::Type> = Port
		.Hooks
		.iter()
		.filter(|Each| Each.as_str() != "retire")
		.map(|Hook| {
			crate::Step::Type {
				Command:String::new(),

				Digest:Operational::Seal::Digest(&[Profile, Input, Hook]),

				Gate:String::new(),

				ID:format!("{}/{}", Port.ID, Hook),

				Input:Input.to_string(),

				Outcome:String::from("Pending"),

				Procedure:Port.ID.clone(),

				Profile:Profile.to_string(),

				Receipt:String::new(),
			}
		})
		.collect();

	if Steps.is_empty() {
		return Err(format!("port `{}` declares no steps", Port.ID));
	}

	Ok(Steps)
}

/// The digest of a whole plan: `Model::Digest_Of` over each step's
/// `ID|Profile|Digest` joined by `;`.
pub fn Plan_Digest(Steps:&[crate::Step::Type]) -> String {

	let mut Lines:Vec<String> = Steps
		.iter()
		.map(|Each| format!("{}|{}|{}", Each.ID, Each.Profile, Each.Digest))
		.collect();

	// Sorted by line, so the digest is independent of slice order: a plan in
	// port order and the same rows read back in key order agree.
	Lines.sort();

	Projective::File::Digest_Of(&Lines.join(";"))
}

/// The hooks the export runner wires: every non-retire hook of
/// `Procedure/Export`, in port order. `retire` is terminal and has no handler.
pub const Export_Handlers:&[&str] = &[
	"resolve", "derive", "compile", "stage", "build", "package", "verify",

	"settle",
];

/// The hooks the infer runner wires: every non-retire hook of
/// `Procedure/Infer`, in port order. `retire` is terminal and has no handler.
pub const Infer_Handlers:&[&str] =
	&["scan", "parse", "extract", "lower", "project", "verify", "settle"];

/// The hooks the substitute runner wires: every non-retire hook of
/// `Procedure/Substitute`, in port order. `retire` is terminal and has no
/// handler.
pub const Substitute_Handlers:&[&str] =
	&["resolve", "contract", "lower", "wire", "verify", "settle"];

/// Advance one step of a procedure plan: the pure transition function over
/// `Step` rows.
///
/// ## Why this exists
///
/// The runner folds the plan, calls one handler per hook and records what the
/// handler produced. `Advance` is that record: it finds the step for the hook
/// in the plan's procedure, checks the lifecycle transition and stamps the
/// outcome, digest, command, gate and receipt onto a clone of the plan.
///
/// ## What it refuses
///
/// - An empty plan: refused, a plan needs steps.
/// - A hook with no step in the plan: refused, naming the hook.
/// - An outcome outside `Ran`, `Refused` or `Settled`: refused, naming the
///   outcome.
/// - A transition other than `Pending -> Ran|Refused` or `Ran -> Settled`:
///   refused, naming the step id and the current and next outcome.
/// - A `Ran` or `Settled` step without a digest: refused, naming the step.
pub fn Advance(
	Steps:&[crate::Step::Type],

	Hook:&str,

	Outcome:&str,

	Digest:&str,

	Command:&str,

	Gate:&str,

	Receipt:&str,
) -> Result<Vec<crate::Step::Type>, String> {

	let First = S!(Let_Some(Steps.first(), First, {
		return Err(String::from("a procedure plan needs steps"));
	}));

	let ID = format!("{}/{}", First.Procedure, Hook);

	let mut Updated = Steps.to_vec();

	let Step =
		S!(Let_Some(Updated.iter_mut().find(|Each| Each.ID == ID), Step, {
			return Err(format!(
				"procedure plan `{}` has no step for hook `{Hook}`",

				First.Procedure
			));
		}));

	S!(Guard(
		matches!(Outcome, "Ran" | "Refused" | "Settled"),

		format!("step `{}` has unknown outcome `{Outcome}`", Step.ID)
	));

	let Allowed = match Step.Outcome.as_str() {
		"Pending" => matches!(Outcome, "Ran" | "Refused"),

		"Ran" => Outcome == "Settled",

		_ => false,
	};

	S!(Guard(
		Allowed,

		format!(
			"step `{}` cannot move from `{}` to `{Outcome}`",

			Step.ID, Step.Outcome
		)
	));

	if matches!(Outcome, "Ran" | "Settled") && Digest.is_empty() {
		return Err(format!("step `{}` needs a digest", Step.ID));
	}

	Step.Outcome = Outcome.to_string();

	Step.Digest = Digest.to_string();

	Step.Command = Command.to_string();

	Step.Gate = Gate.to_string();

	Step.Receipt = Receipt.to_string();

	Ok(Updated)
}

/// Settle a completed procedure plan: every step must be `Ran`; each becomes
/// `Settled` with its own digest, command and gate preserved and the given
/// receipt id stamped onto it.
///
/// ## Why this exists
///
/// `Run` leaves each executed step `Ran` and `Advance` only moves one hook at
/// a time; `Receipt` needs every step `Settled`. `Settle` is the pure bridge:
/// it folds the whole ran plan into settled rows under one receipt id so the
/// receipt can be derived from the plan itself.
///
/// ## What it refuses
///
/// - An empty plan: refused, a procedure plan needs steps.
/// - An empty receipt id: refused, a settled step needs a receipt id.
/// - A step whose outcome is not `Ran`: refused, naming the step and its
///   outcome.
/// - A step id without the `<Procedure>/` prefix: refused, naming the step.
pub fn Settle(
	Steps:&[crate::Step::Type],

	Receipt:&str,
) -> Result<Vec<crate::Step::Type>, String> {

	if Steps.is_empty() {
		return Err(String::from("a procedure plan needs steps"));
	}

	if Receipt.is_empty() {
		return Err(String::from("a settled step needs a receipt id"));
	}

	let mut Out:Vec<crate::Step::Type> = Steps.to_vec();

	for Step in Steps {
		if Step.Outcome != "Ran" {
			return Err(format!(
				"step `{}` is {}: only a ran step settles",

				Step.ID, Step.Outcome
			));
		}

		let Prefix = format!("{}/", Step.Procedure);

		let Hook = S!(Let_Some(Step.ID.strip_prefix(&Prefix), Hook, {
			return Err(format!(
				"step `{}` has no hook id under `{Prefix}`",

				Step.ID
			));
		}));

		Out = Advance(
			&Out,

			Hook,

			"Settled",

			&Step.Digest,

			&Step.Command,

			&Step.Gate,

			Receipt,
		)?;
	}

	Ok(Out)
}

/// Derive the receipt from a fully settled plan: the receipt's output is the
/// plan digest, its revision the plan's input, its rule the procedure id, its
/// element `Maintain` and its verdict `admitted`.
///
/// ## Why this exists
///
/// A plan that ran every hook has one outcome: its receipt. Deriving the
/// receipt from the step rows keeps the journal entry a function of what the
/// steps recorded, instead of a separate fact a caller could disagree with.
///
/// ## What it refuses
///
/// - An empty plan: refused, a receipt needs steps.
/// - Any step not `Settled`: refused, naming the first such step and its
///   outcome.
pub fn Receipt(
	Steps:&[crate::Step::Type],
) -> Result<crate::Receipt::Type, String> {

	if Steps.is_empty() {
		return Err(String::from("a procedure receipt needs steps"));
	}

	for Step in Steps {
		if Step.Outcome != "Settled" {
			return Err(format!(
				"step `{}` is {}: only a settled plan has a receipt",

				Step.ID, Step.Outcome
			));
		}
	}

	let Output = Plan_Digest(Steps);

	let Prefix:String = Output.chars().take(12).collect();

	Ok(crate::Receipt::Type {
		Element:String::from("Maintain"),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		ID:format!("{}-{}", Steps[0].Profile, Prefix),

		Output,

		Revision:Steps[0].Input.clone(),

		Rule:Steps[0].Procedure.clone(),

		Verdict:String::from("admitted"),
	})
}

/// Run a procedure target: a procedure is not a reducer - it runs outside any
/// transaction and opens its own via `Family::Txn`. Refuses to run inside an
/// active transaction (a reducer cannot call a procedure).
pub fn Dispatch(Store:&std::path::Path, Target:&str) -> Result<String, String> {

	if crate::Family::In_Txn() {
		return Err(format!(
			"procedure `{Target}` cannot run inside a transaction"
		));
	}

	crate::Family::Txn(Store, || crate::Reducer::Run(Store, Target))
}
