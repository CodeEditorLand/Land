//! # LibraryStore::Rule::Apply: fold rules over rails to a bounded fixed point
//!
//! ## Contract
//!
//! - `Fn(<Existing>, <Rules>, <Budget>) -> Result`: MUST fold rules over
//!   existing rails through `Kernel::Fix::Fix` to a fixed point bounded by
//!   `Budget` (minimum 1), deriving `All`, `Any`, `Not`, `Implies` and `Unless`
//!   rails.
//! - MUST append `Touch` rows only on state change and MUST be idempotent: a
//!   second run with the same inputs changes nothing.
//! - MUST refuse an absent input rail by name, a cycle or a runaway exceeding
//!   `Budget` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Driver: `Kernel::Fix::Fix`; law: idempotent and bounded; gate: `Result` on
//!   `Oscillates`/`Unsettled`/`Step`.
//! - Cohesive mechanism: the fold and its single-rule evaluation step.

use bbtree::unsync::BBTreeMap;

// Implementation detail: evaluate one rule against the current rail states;
// `On` is `true`, `Off` is `false`, an absent input is refused by name.
fn Evaluate(
	One:&crate::Rule::Type,

	States:&BBTreeMap<String, bool>,
) -> Result<bool, String> {

	let mut Values:Vec<bool> = Vec::new();

	for Input in &One.Inputs {
		let Value = S!(Let_Some(States.get(Input), Value, {
			return Err(format!(
				"rule `{}` names absent rail `{Input}` (Unknown refuses)",

				One.ID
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

		Other => Err(format!("rule `{}` has unknown kind `{Other}`", One.ID)),
	}
}

/// Fold rules over the existing rails to a fixed point (bounded by `Budget`,
/// default 4): returns the rails (existing plus derived) and only the touches
/// whose state changed. Idempotent: a second run with the same inputs changes
/// nothing.
pub fn Fn(
	Existing:&[crate::Rail::Type],

	Rules:&[crate::Rule::Type],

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
				.map(|Each| (Each.ID.clone(), Each.State == "On"))
				.collect();

			for One in Rules {
				let State = match Evaluate(One, &States)? {
					true => "On",

					false => "Off",
				};

				let Previous = Rails
					.iter()
					.find(|Each| Each.ID == One.Target)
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

				match Rails.iter_mut().find(|Each| Each.ID == One.Target) {
					Some(Each) => {
						Each.State = String::from(State);

						Each.Seq = Seq;

						Each.Digest = Digest;
					},

					None => {
						Rails.push(crate::Rail::Type {
							Digest,

							ID:One.Target.clone(),

							Seq,

							State:String::from(State),
						});
					},
				}

				Touches.push(crate::Rail::Touch {
					By:String::from("Rule::Apply::Fn"),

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
