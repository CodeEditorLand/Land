//! # LibraryStore::Build::Model::Replay: render the Replay projection: the state digest and the inputs it came from

/// Render the Replay projection: the state digest and the inputs it came from.
pub fn Fn(
	Element: &str,

	Revision: &str,

	State: &crate::Foundation::Replay::State::ReplayStateRow,
) -> String {
	let Rows: Vec<Vec<String>> = State
		.Inputs
		.iter()
		.map(|(Name, Digest)| vec![Name.clone(), Digest.clone()])
		.collect();

	let Table = Projective::Render::Render::Fn(
		Element,
		"Replay",
		Revision,
		&["Input", "Digest"],
		&Rows,
	);

	format!("{Table}\nstate digest: `{}`\n", State.Digest)
}

use super::*;
