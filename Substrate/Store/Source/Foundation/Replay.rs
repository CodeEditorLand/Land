//! # LibraryStore::Foundation::Replay: the state digest a replay of the store yields
//!
//! ## Contract
//!
//! - `Replay::Fn(Store)` MUST reduce keys table, change journal, active
//!   selection and every family's row count into one state digest, naming each
//!   input's digest.
//! - Replaying the same store twice MUST yield the same digest; an absent store
//!   MUST be named.
//!
//! ## Limits
//!
//! - One digest over named inputs makes same-state checkable and drift visible.
//! - No replay without a digest.

#[path = "Replay/State.rs"]
pub mod State;

/// Replay the store's inputs into one state digest.
pub fn Fn(Store:&Path) -> Result<State::Struct, String> {

	let Inputs = vec![
		(
			String::from("Key"),

			Projective::File::Digest_Of::Fn(
				&S!(crate::Inventory::Key::Collect(Store) |> Default)
					.iter()
					.map(|Each| Each.Key())
					.collect::<Vec<_>>()
					.join("\n"),
			),
		),

		(
			String::from("Change"),

			Tabular::Storage::Row::Digest::Fn(
				&S!(crate::Knowledge::Change::Read(Store) |> Default),

				|Each| Each.Key(),
			)?,
		),

		(
			String::from("Selection"),

			Projective::File::Digest_Of::Fn(
				&crate::Contract::Selection::Active::Fn(Store)
					.map(|Each| format!("{}+{}", Each.Composition, Each.Host))
					.unwrap_or_else(|_| String::from("none")),
			),
		),

		(
			String::from("Families"),

			Projective::File::Digest_Of::Fn(
				&crate::Foundation::Family::All::Fn()
					.iter()
					.filter(|Each| Each.Name != "Round")
					.map(|Each| {
						format!(
							"{}={}",

							Each.Name,

							(Each.Count)(Store).unwrap_or(0)
						)
					})
					.collect::<Vec<_>>()
					.join(";"),
			),
		),
	];

	let Joined = Inputs
		.iter()
		.map(|(Name, Digest)| format!("{Name}={Digest}"))
		.collect::<Vec<_>>()
		.join("|");

	Ok(State::Struct {
		Digest:Projective::File::Digest_Of::Fn(&Joined),
		Inputs,
	})
}

use std::path::Path;
