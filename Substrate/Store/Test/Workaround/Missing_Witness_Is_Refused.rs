//! # LibraryStore::Test::Workaround::Missing_Witness_Is_Refused: Missing Witness Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Missing_Witness_Is_Refused` case as authored.

#[test]
fn Fn() {

	let mut Each = Row();

	Each.Witness.clear();

	assert!(Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Workflow::Workaround::{Type, Validate};

use crate::Support::Workflow::Workaround::Row::Fn as Row;
