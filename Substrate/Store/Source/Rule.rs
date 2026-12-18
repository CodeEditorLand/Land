//! # Store::Rule: a rail derived from other rails
//!
//! ## What this is
//!
//! `Rule` rows: `{ Id, Target, Kind, Inputs, Derivation, Digest }` - one rule
//! that derives a target rail (`Rail/<Target>`) from input rails:
//! `All` (all inputs On), `Any` (one input On), `Not` (the one input is Off),
//! `Implies` (first implies second), `Unless` (first On and second Off). The
//! row is self-sealing over `Id|Target|Kind|Inputs`.
//!
//! ## Why it exists
//!
//! Flags used to be hand-spelled per surface; a flag derived from other flags
//! had no record and no gate. As rows, `Rule::Apply` folds the rules over the
//! existing rails to a fixed point (bounded), appends `Touch` rows only when a
//! state changes, and refuses an input rail that is absent (`Unknown` refuses)
//! or a cycle (budget exhausted).
//!
//! ## What it refuses
//!
//! - A rule without an id, target, kind or input.
//! - A kind outside `All`, `Any`, `Not`, `Implies`, `Unless`, or a wrong arity
//!   for the kind.
//! - A digest that does not match the row.
//! - An absent input rail, or a fixed point not reached within the budget.

use std::collections::BTreeMap;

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
		crate::Seal::Require(
			"a rule",

			&[
				("Id", &Each.Id),

				("Target", &Each.Target),

				("Kind", &Each.Kind),
			],
		)?;

		crate::Seal::One_Of(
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

		crate::Seal::Sealed("rule", &Each.Id, &Each.Digest, &Digest_For(Each))?;

		Ok(())
	},

	Message: "every rule names its id, target, kind, inputs and digest",
}

/// SHA-256 over the rule's identity and inputs.
pub fn Digest_For(Each:&Type) -> String {
	let Inputs = Each.Inputs.join(",");

	crate::Seal::Digest(&[&Each.Id, &Each.Target, &Each.Kind, &Inputs])
}

/// Evaluate one rule against the current rail states: `On` is `true`, `Off` is
/// `false`, an absent input is refused by name.
pub fn Evaluate(
	One:&Type,

	States:&BTreeMap<String, bool>,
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
	let Result = ::Kernel::Fix::Fix(
		(Existing.to_vec(), Vec::new()),
		Budget.max(1),
		|(Rails, Touches), _Pass| {
			let mut Rails = Rails.clone();

			let mut Touches = Touches.clone();

			let States:BTreeMap<String, bool> = Rails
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

				let Digest = crate::Seal::Digest(&[&One.Target, State]);

				match Rails.iter_mut().find(|Each| Each.Id == One.Target) {
					Some(Each) => {
						Each.State = String::from(State);

						Each.Seq = Seq;

						Each.Digest = Digest;
					},

					None => {
						Rails.push(crate::Rail::Type {
							Id:One.Target.clone(),

							State:String::from(State),

							Seq,

							Digest,
						});
					},
				}

				Touches.push(crate::Rail::Touch {
					Rail:One.Target.clone(),

					By:String::from("Rule::Apply"),

					Event:String::from(Event),

					State:String::from(State),

					Seq,
				});
			}

			Ok((Rails, Touches))
		},
	);

	match Result {
		Ok((State, _Pass)) => Ok(State),

		Err(::Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		Err(::Kernel::Fix::Fix_Error::Oscillates { .. }) => {
			Err(format!("rule oscillated in {Budget} passes: no fixed point"))
		},

		Err(::Kernel::Fix::Fix_Error::Unsettled { .. }) => {
			Err(format!(
				"rule did not settle in {Budget} passes: no fixed point"
			))
		},
	}
}
