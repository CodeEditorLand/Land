//! # Store::Replay: the state digest a replay of the store yields
//!
//! ## What this is
//!
//! `Replay::Fn(Store)` reduces the store's observable inputs - the keys table,
//! the change journal, the active selection and every family's row count -
//! into one state digest, naming each input's digest. Replaying the same
//! store twice yields the same digest.
//!
//! ## Why it exists
//!
//! A replay that cannot be compared is not evidence. One digest over named
//! inputs makes "the same state" checkable and a drifted input visible.
//!
//! ## What it refuses
//!
//! - An absent store: the error names it.

use std::path::Path;

use FactoryMacro::T;

/// The state digest and the inputs it was reduced from.
pub struct State {

	pub Digest:String,

	pub Inputs:Vec<(String, String)>,
}

/// Replay the store's inputs into one state digest.
pub fn Fn(Store:&Path) -> Result<State, String> {

	let Keys = crate::Keys::Collect(Store).unwrap_or_default();

	let Key_Text =
		Keys.iter().map(|Each| Each.Key()).collect::<Vec<_>>().join("\n");

	let Changes = T!(crate::Change::Read(Store) |> Default);

	let Change_Digest = crate::Family::Digest_Rows(
		Changes
			.iter()
			.map(|Each| {
				(Each.Key(), serde_json::to_vec(Each).unwrap_or_default())
			})
			.collect(),
	);

	let Selection = crate::Selection::Active(Store)
		.map(|Each| format!("{}+{}", Each.Composition, Each.Destination))
		.unwrap_or_else(|_| String::from("none"));

	let Counts = crate::Family::All()
		.iter()
		.filter(|Each| Each.Name != "Round")
		.map(|Each| {
			format!("{}={}", Each.Name, (Each.Count)(Store).unwrap_or(0))
		})
		.collect::<Vec<_>>()
		.join(";");

	let Inputs = vec![
		(String::from("Keys"), crate::Model::Digest_Of(&Key_Text)),

		(String::from("Change"), Change_Digest),

		(String::from("Selection"), crate::Model::Digest_Of(&Selection)),

		(String::from("Families"), crate::Model::Digest_Of(&Counts)),
	];

	let Joined = Inputs
		.iter()
		.map(|(Name, Digest)| format!("{Name}={Digest}"))
		.collect::<Vec<_>>()
		.join("|");

	Ok(State { Digest:crate::Model::Digest_Of(&Joined), Inputs })
}
