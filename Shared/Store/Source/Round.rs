//! # Store::Round: one round of the fixed-point loop
//!
//! ## What this is
//!
//! `Round` rows: `{ Round, Input, State, Settled }` - which round ran, the
//! digest of the input it consumed, the state hash it produced and whether the
//! state stopped moving (settled = the fixed point was reached).
//!
//! Declared through `Family!` (`Keys: Summary`); the `Maintain Explore` /
//! `Derive` verb (SPIKE-LoopVerb) writes a row per round.
//!
//! ## What it refuses
//!
//! - A round without an input digest or a state hash.
//! - Round 0 (rounds count from 1).


use FactoryMacro::T;
Family! {

	Round,

	Schema: "Land.Knowledge.Round/dev",

	Table: Round,

	Title: "Rounds",

	Projection: "rounds",

	Keys: Summary,

	Fields {
		Round: u64,

		Input: String,

		State: String,

		Settled: bool,
	},

	Key: |Each: &Type| Each.Round.to_string(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Round == 0 {
			return Err(String::from("rounds count from 1"));
		}

		if Each.Input.is_empty() || Each.State.is_empty() {
			return Err(format!(
				"round {} needs an input digest and a state hash",

				Each.Round
			));
		}

		Ok(())
	},

	Message: "every round names its input digest and state hash",
}

/// Run one round over the current store: the input digest covers the keys
/// table, the state hash covers the input and every family's row count; the
/// row is appended and returned. `Settled` is true when the state hash equals
/// the previous round's (the fixed point was reached).
pub fn Advance(Store:&std::path::Path) -> Result<Type, String> {
	let Existing = Read(Store)?;

	let Previous = Existing.last().cloned();

	let Round = T!(Or_Map(Previous.as_ref(), |Each| Each.Round + 1, 1));

	let Keys = crate::Keys::Collect(Store).unwrap_or_default();

	// The Round family itself is excluded from both digests: a round that
	// recorded itself must still see the same state as the round before it,
	// or the fixed point could never be reached.
	let Input = crate::Model::Digest_Of(
		&Keys
			.iter()
			.filter(|Each| Each.Family != "Round")
			.map(|Each| Each.Key())
			.collect::<Vec<_>>()
			.join("\n"),
	);

	let Counts = crate::Family::All()
		.iter()
		.filter(|Each| Each.Name != "Round")
		.map(|Each| {
			format!("{}={}", Each.Name, T!(Or((Each.Count)(Store), 0)))
		})
		.collect::<Vec<_>>()
		.join(";");

	let State = crate::Model::Digest_Of(&format!("{Input}|{Counts}"));

	let Settled =
		T!(Or_Map(Previous.as_ref(), |Each| Each.State == State, false));

	let Row = Type { Round, Input, State, Settled };

	let mut Rows = Existing;

	Rows.push(Row.clone());

	Write(Store, &Rows)?;

	Ok(Row)
}
