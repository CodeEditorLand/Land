//! # LibraryStore::Flow::Round: one round of the fixed-point loop
//!
//! ## Contract
//!
//! - `Round` rows: `{ Round, Input, State, Settled }` — which round ran, the
//!   digest of the input it consumed, the state hash it produced and whether
//!   the state stopped moving (`Settled` = the fixed point was reached).
//! - `Advance(<Store>) -> <Round>`: `Input` MUST cover every family's table
//!   content digest (`Family::Snapshot::Digest`), excluding `Round` and
//!   `Commitlog` because they record the round itself; `State` MUST cover
//!   `Input` and every remaining family's row count (`Family::Snapshot::
//!   Count`); `Settled` MUST be true iff `State` equals the previous round's
//!   `State`.
//! - `Round` MUST count from 1; a round without an input digest or a state hash
//!   is refused at write.
//!
//! ## Limits
//!
//! - Declared through `Family!` (`Key_Mode: Summary`); the `Maintain Explore` /
//!   `Derive` verb writes a row per round.
//! - A first round has no previous state, so `Settled` is false; the second
//!   round with unchanged content settles.
//! - An absent store is refused by `Read`; write a row first to create it.
//! - Schema index: declares the child `Advance`; callers name the leaf
//!   `Round::Advance::Fn`.

#[path = "Round/Advance.rs"]
pub mod Advance;

Family! {

	Round,

	Schema: "Land.Knowledge.Round/dev",

	Table: Tabular::Storage::Table::Foundation::Runtime::Round::Const,

	Title: "Rounds",

	Projection: "rounds",

	Key_Mode: Summary,

	Field {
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
