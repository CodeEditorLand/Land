//! # LibraryStore::Test::Workaround::Unknown_Regime_Token_Is_Refused: Unknown Regime Token Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Unknown_Regime_Token_Is_Refused` case as authored.

#[test]
fn Fn() {

	let mut Each = Row();

	Each.Regime = vec![String::from("TierIPC=Tauri")];

	assert!(Validate(Path::new(""), &Each).is_err());

	Each.Regime = vec![String::from("Node")];

	assert!(Validate(Path::new(""), &Each).is_err());

	Each.Regime = Vec::new();

	assert!(Validate(Path::new(""), &Each).is_ok());
}

use std::path::Path;

use LibraryStore::Workflow::Workaround::{Type, Validate};

use crate::Support::Workflow::Workaround::Row::Fn as Row;
