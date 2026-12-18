//! # Store::Procedure: the pure machinery every operating procedure shares
//!
//! ## What this is
//!
//! The functions over `Step` rows that any procedure on a `Port` uses:
//!
//! `Plan` derives the steps from the port's own hook list: one `Pending` step
//! per hook in port order, excluding the terminal `retire`, each carrying
//! `Id = <Port.Id>/<Hook>`, `Procedure = <Port.Id>` and a digest over
//! `profile|input|hook`. `Plan_Digest` seals the whole plan as a digest over
//! each step's `Id|Profile|Digest` joined by `;` (sorted, order-independent).
//!
//! `Advance` is the pure transition function over those rows: one hook's
//! outcome moves its step from `Pending` to `Ran` or `Refused`, and `Ran` to
//! `Settled`, recording digest, command, gate and receipt. `Export_Handlers`
//! names the hooks the export runner wires - every non-retire hook of
//! `Procedure/Export`, in port order (`retire` is terminal and has no
//! handler).
//!
//! `Settle` transitions a completed plan to `Settled` with one receipt id:
//! only a fully `Ran` plan settles, each step keeps its own digest, command
//! and gate and takes the given receipt id.
//!
//! `Receipt` derives the run's receipt from a fully settled plan: the output
//! is the plan digest, the revision is the plan's input, the rule is the
//! procedure id (`Step.Procedure`), the element is `Maintain` and the verdict
//! is `admitted`.
//!
//! ## Why it exists
//!
//! Every procedure (export, infer, ...) is a lifecycle port plus per-hook
//! step records, not a hand-ordered transaction. The plan, the transition and
//! the receipt are functions of the rows, so the same machinery serves every
//! procedure and a procedure's runner only supplies the per-hook handlers.
//!
//! ## What it refuses
//!
//! - `Plan` without a profile: refused, a plan needs one.
//! - `Plan` on a port whose hooks are only `retire`: refused, naming the port.
//! - `Advance` on an empty plan, a hook with no step, an outcome outside `Ran`,
//!   `Refused` or `Settled`, a transition other than `Pending -> Ran|Refused`
//!   or `Ran -> Settled`, or a `Ran`/`Settled` step without a digest: refused,
//!   naming the step or outcome.
//! - `Settle` on an empty plan, an empty receipt id, a step whose outcome is
//!   not `Ran`, or a step id without the `<Procedure>/` prefix: refused, naming
//!   the step or receipt.
//! - `Receipt` on an empty plan, or on a plan with any step not `Settled`:
//!   refused, naming the first unsettled step and its outcome.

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
				Id:format!("{}/{}", Port.Id, Hook),

				Procedure:Port.Id.clone(),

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
pub fn Plan_Digest(Steps:&[crate::Step::Type]) -> String {
	let mut Lines:Vec<String> = Steps
		.iter()
		.map(|Each| format!("{}|{}|{}", Each.Id, Each.Profile, Each.Digest))
		.collect();

	// Sorted by line, so the digest is independent of slice order: a plan in
	// port order and the same rows read back in key order agree.
	Lines.sort();

	crate::Model::Digest_Of(&Lines.join(";"))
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
	let Some(First) = Steps.first() else {
		return Err(String::from("a procedure plan needs steps"));
	};

	let Id = format!("{}/{}", First.Procedure, Hook);

	let mut Updated = Steps.to_vec();

	let Some(Step) = Updated.iter_mut().find(|Each| Each.Id == Id) else {
		return Err(format!(
			"procedure plan `{}` has no step for hook `{Hook}`",
			First.Procedure
		));
	};

	if !matches!(Outcome, "Ran" | "Refused" | "Settled") {
		return Err(format!(
			"step `{}` has unknown outcome `{Outcome}`",
			Step.Id
		));
	}

	let Allowed = match Step.Outcome.as_str() {
		"Pending" => matches!(Outcome, "Ran" | "Refused"),

		"Ran" => Outcome == "Settled",

		_ => false,
	};

	if !Allowed {
		return Err(format!(
			"step `{}` cannot move from `{}` to `{Outcome}`",
			Step.Id, Step.Outcome
		));
	}

	if matches!(Outcome, "Ran" | "Settled") && Digest.is_empty() {
		return Err(format!("step `{}` needs a digest", Step.Id));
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
				Step.Id, Step.Outcome
			));
		}

		let Prefix = format!("{}/", Step.Procedure);

		let Some(Hook) = Step.Id.strip_prefix(&Prefix) else {
			return Err(format!(
				"step `{}` has no hook id under `{Prefix}`",
				Step.Id
			));
		};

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
				Step.Id, Step.Outcome
			));
		}
	}

	let Output = Plan_Digest(Steps);

	let Prefix:String = Output.chars().take(12).collect();

	Ok(crate::Receipt::Type {
		Element:String::from("Maintain"),

		Id:format!("{}-{}", Steps[0].Profile, Prefix),

		Rule:Steps[0].Procedure.clone(),

		Revision:Steps[0].Input.clone(),

		Output,

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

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
