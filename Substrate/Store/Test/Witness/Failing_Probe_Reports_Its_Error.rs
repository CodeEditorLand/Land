//! # LibraryStore::Test::Witness::Failing_Probe_Reports_Its_Error: Failing Probe Reports Its Error
//!
//! ## Contract
//!
//! - `Fn` pins the `Failing_Probe_Reports_Its_Error` case as authored.

#[test]
fn Fn() {

	assert_eq!(Failing::Probe(Path::new("")).unwrap_err(), "symptom observed");
}

use std::path::Path;

use crate::Support::Workflow::Witness::Failing;
