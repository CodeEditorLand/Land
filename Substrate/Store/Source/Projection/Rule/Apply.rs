//! # LibraryStore::Projection::Rule::Apply: fold rules over rails to a bounded fixed point
//!
//! ## Contract
//!
//! - `Fn(<Existing>, <Rules>, <Budget>) -> Result`: MUST fold rules over
//!   existing rails through `Kernel::Fix::Run::Fn` to a fixed point bounded by
//!   `Budget` (minimum 1), deriving `All`, `Any`, `Not`, `Implies` and `Unless`
//!   rails.
//! - MUST append `Touch` rows only on state change and MUST be idempotent: a
//!   second run with the same inputs changes nothing.
//! - MUST refuse an absent input rail by name, a cycle or a runaway exceeding
//!   `Budget` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Driver: `Kernel::Fix::Run::Fn`; law: idempotent and bounded; gate:
//!   `Result` on `Oscillates`/`Unsettled`/`Step`.
//! - Cohesive mechanism: the fold and its single-rule evaluation step.

#[path = "Apply/Evaluate.rs"]
pub mod Evaluate;

/// Fold rules over the existing rails to a fixed point (bounded by `Budget`,
/// default 4): returns the rails (existing plus derived) and only the touches
/// whose state changed. Idempotent: a second run with the same inputs changes
/// nothing.
pub fn Fn(
	Existing: &[crate::Flow::Rail::Type],

	Rules: &[crate::Projection::Rule::Type],

	Budget: usize,
) -> Result<(Vec<crate::Flow::Rail::Type>, Vec<crate::Flow::Rail::Touch>), String>
{
	let Result = Kernel::Fix::Run::Fn(
		(Existing.to_vec(), Vec::new()),
		Budget.max(1),
		|(Rails, Touches), _Pass| {
			let mut Rails = Rails.clone();

			let mut Touches = Touches.clone();

			let States: BBTreeMap<String, bool> = Rails
				.iter()
				.map(|Each| (Each.ID.clone(), Each.State == "On"))
				.collect();

			for One in Rules {
				let State = match Evaluate::Fn(One, &States)? {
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

				let Digest =
					Operational::Seal::Digest::Fn(&[&One.Target, State]);

				match Rails.iter_mut().find(|Each| Each.ID == One.Target) {
					Some(Each) => {
						Each.State = String::from(State);

						Each.Seq = Seq;

						Each.Digest = Digest;
					},

					None => {
						Rails.push(crate::Flow::Rail::Type {
							Digest,

							ID: One.Target.clone(),

							Seq,

							State: String::from(State),
						});
					},
				}

				Touches.push(crate::Flow::Rail::Touch {
					By: String::from("Rule::Apply::Fn"),

					Event: String::from(Event),

					Rail: One.Target.clone(),

					Seq,

					State: String::from(State),
				});
			}

			Ok((Rails, Touches))
		},
	);

	match Result {
		Ok((State, _Pass)) => Ok(State),

		Err(Kernel::Fix::Error::FixErrorEnum::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Error::FixErrorEnum::Oscillates { .. }) => {
			Err(format!("rule oscillated in {Budget} passes: no fixed point"))
		},

		Err(Kernel::Fix::Error::FixErrorEnum::Unsettled { .. }) => {
			Err(format!(
				"rule did not settle in {Budget} passes: no fixed point"
			))
		},
	}
}

use bbtree::unsync::BBTreeMap;
