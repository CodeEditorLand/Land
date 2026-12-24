//! # LibraryStore::Test::Witness::Probe_Runs_The_Authored_Body: Probe Runs The Authored Body
//!
//! ## Contract
//!
//! - `Fn` pins the `Probe_Runs_The_Authored_Body` case as authored.

use std::path::Path;
use crate::Support::Workflow::Witness::Example;

#[test]
fn Fn() {
	assert!(Example::Probe(Path::new("")).is_ok());
}
