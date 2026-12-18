//! # Store::Replay: the state digest a replay of the store yields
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

use std::path::Path;

/// The state digest and the inputs it was reduced from.
pub struct State {
	pub Digest:String,

	pub Inputs:Vec<(String, String)>,
}

/// Replay the store's inputs into one state digest.
pub fn Fn(Store:&Path) -> Result<State, String> {
	let Keys = S!(crate::Key::Collect(Store) |> Default);

	let Key_Text =
		Keys.iter().map(|Each| Each.Key()).collect::<Vec<_>>().join("\n");

	let Changes = S!(crate::Change::Read(Store) |> Default);

	let Change_Digest = crate::Family::Digest_Rows(
		Changes
			.iter()
			.map(|Each| (Each.Key(), S!(serde_json::to_vec(Each) |> Default)))
			.collect(),
	);

	let Selection = crate::Selection::Active(Store)
		.map(|Each| format!("{}+{}", Each.Composition, Each.Host))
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
		(String::from("Key"), crate::Model::Digest_Of(&Key_Text)),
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
