//! # Store::Rule: a rail derived from other rails
//!
//! ## Contract
//!
//! - `Rule` rows `{ Id, Target, Kind, Inputs, Derivation, Digest }` MUST derive
//!   a target rail from input rails via `All`, `Any`, `Not`, `Implies` or
//!   `Unless`.
//! - `Rule::Apply` MUST fold rules over existing rails to a bounded fixed
//!   point, append `Touch` rows only on state change, and refuse an absent
//!   input rail or a cycle.
//! - A rule without an id, target, kind or input, or with a kind outside the
//!   five, MUST be refused.
//!
//! ## Limits
//!
//! - Rows are self-sealing over `Id|Target|Kind|Inputs`; a digest that does not
//!   match the row, a kind outside the five, an absent input rail or an
//!   unreached fixed point is refused.
//!
//! - No hand-spelled per-surface flags; derived flags are rules in the store.

use bbtree::unsync::BBTreeMap;

Family! {

	Rule,

	Schema: "Land.Knowledge.Rule/dev",

	Table: Rule,

	Title: "Rules",

	Projection: "rules",

	Key_Mode: Summary,

	Field {
		/// Stable rule id (`Telemetry.Marks`, ...).
		Id: String,

		/// The target rail id the rule derives (`Rail/Feature/...`).
		Target: String,

		/// `All` | `Any` | `Not` | `Implies` | `Unless`.
		Kind: String,

		/// The input rail ids, in the order the kind reads them.
		Inputs: Vec<String>,

		/// What produced this rule.
		Derivation: String,

		/// SHA-256 over `Id|Target|Kind|Inputs`.
		Digest: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require(
			"a rule",

			&[
				("Id", &Each.Id),

				("Target", &Each.Target),

				("Kind", &Each.Kind),
			],
		)?;

		Operational::Seal::One_Of(
			"rule",

			&Each.Id,

			"kind",

			&Each.Kind,

			&["All", "Any", "Not", "Implies", "Unless"],
		)?;

		if Each.Inputs.is_empty() {
			return Err(format!("rule `{}` names no input rail", Each.Id));
		}

		let Needed = match Each.Kind.as_str() {
			"Not" => Some(1),

			"Implies" | "Unless" => Some(2),

			_ => None,
		};

		if let Some(Needed) = Needed {
			if Each.Inputs.len() != Needed {
				return Err(format!(
					"rule `{}` kind `{}` needs {Needed} input(s), got {}",

					Each.Id,

					Each.Kind,

					Each.Inputs.len()
				));
			}
		}

		Operational::Seal::Sealed("rule", &Each.Id, &Each.Digest, &Digest_For(Each))?;

		Ok(())
	},

	Message: "every rule names its id, target, kind, inputs and digest",
}

/// SHA-256 over the rule's identity and inputs.
pub fn Digest_For(Each:&Type) -> String {

	let Inputs = Each.Inputs.join(",");

	Operational::Seal::Digest(&[&Each.Id, &Each.Target, &Each.Kind, &Inputs])
}

/// Evaluate one rule against the current rail states: `On` is `true`, `Off` is
/// `false`, an absent input is refused by name.
pub fn Evaluate(
	One:&Type,

	States:&BBTreeMap<String, bool>,
) -> Result<bool, String> {

	let mut Values:Vec<bool> = Vec::new();

	for Input in &One.Inputs {
		let Value = S!(Let_Some(States.get(Input), Value, {
			return Err(format!(
				"rule `{}` names absent rail `{Input}` (Unknown refuses)",

				One.Id
			));
		}));

		Values.push(*Value);
	}

	match One.Kind.as_str() {
		"All" => Ok(Values.iter().all(|Each| *Each)),

		"Any" => Ok(Values.iter().any(|Each| *Each)),

		"Not" => Ok(!Values[0]),

		"Implies" => Ok(!Values[0] || Values[1]),

		"Unless" => Ok(Values[0] && !Values[1]),

		Other => Err(format!("rule `{}` has unknown kind `{Other}`", One.Id)),
	}
}

/// Fold rules over the existing rails to a fixed point (bounded by `Budget`,
/// default 4): returns the rails (existing plus derived) and only the touches
/// whose state changed. Idempotent: a second run with the same inputs changes
/// nothing.
pub fn Apply(
	Existing:&[crate::Rail::Type],

	Rules:&[Type],

	Budget:usize,
) -> Result<(Vec<crate::Rail::Type>, Vec<crate::Rail::Touch>), String> {

	let Result = Kernel::Fix::Fix(
		(Existing.to_vec(), Vec::new()),

		Budget.max(1),

		|(Rails, Touches), _Pass| {
			let mut Rails = Rails.clone();

			let mut Touches = Touches.clone();

			let States:BBTreeMap<String, bool> = Rails
				.iter()
				.map(|Each| (Each.Id.clone(), Each.State == "On"))
				.collect();

			for One in Rules {
				let State = match Evaluate(One, &States)? {
					true => "On",

					false => "Off",
				};

				let Previous = Rails
					.iter()
					.find(|Each| Each.Id == One.Target)
					.map(|Each| (Each.State.clone(), Each.Seq));

				if Previous.as_ref().map(|(Was, _)| Was.as_str()) == Some(State)

				{
					continue;
				}

				let Seq =
					Previous.as_ref().map(|(_, Seq)| Seq + 1).unwrap_or(1);

				let Event = match Previous {
					None => "Born",

					Some(_) => "Changed",
				};

				let Digest = Operational::Seal::Digest(&[&One.Target, State]);

				match Rails.iter_mut().find(|Each| Each.Id == One.Target) {
					Some(Each) => {
						Each.State = String::from(State);

						Each.Seq = Seq;

						Each.Digest = Digest;
					},

					None => {
						Rails.push(crate::Rail::Type {
							Digest,

							Id:One.Target.clone(),

							Seq,

							State:String::from(State),
						});
					},
				}

				Touches.push(crate::Rail::Touch {
					By:String::from("Rule::Apply"),

					Event:String::from(Event),

					Rail:One.Target.clone(),

					Seq,

					State:String::from(State),
				});
			}

			Ok((Rails, Touches))
		},
	);

	match Result {
		Ok((State, _Pass)) => Ok(State),

		Err(Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Fix_Error::Oscillates { .. }) => {
			Err(format!("rule oscillated in {Budget} passes: no fixed point"))
		},

		Err(Kernel::Fix::Fix_Error::Unsettled { .. }) => {
			Err(format!(
				"rule did not settle in {Budget} passes: no fixed point"
			))
		},
	}
}
