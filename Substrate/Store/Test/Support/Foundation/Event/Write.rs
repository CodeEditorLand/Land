//! # LibraryStore::Test::Support::Foundation::Event::Write: Write fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Write` fixture.

pub fn Fn(At:&std::path::Path, Event:bool) -> Result<usize, String> {

	let Row = vec!["a".to_string(), "b".to_string()];

	Family::Write_Rows::Fn(
		At,

		"Event_Probe",

		Probe,

		&Row,

		|Each:&String| Each.clone(),

		|_Store:&std::path::Path, _Each:&String| Ok(()),

		None,

		false,

		None,

		Event,
	)
}

use std::path::PathBuf;

use redb::TableDefinition;

use LibraryStore::Foundation::Family;

use crate::Support::Shared::Scratch::Fn as Scratch;

use super::Probe::Const as Probe;
