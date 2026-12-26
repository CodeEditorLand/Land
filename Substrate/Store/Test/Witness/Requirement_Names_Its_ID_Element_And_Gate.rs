//! # LibraryStore::Test::Witness::Requirement_Names_Its_ID_Element_And_Gate: Requirement Names Its ID Element And Gate
//!
//! ## Contract
//!
//! - `Fn` pins the `Requirement_Names_Its_ID_Element_And_Gate` case as
//!   authored.

#[test]
fn Fn() {

	let Row = Example::Requirement();

	assert_eq!(Example::ID, "Example_Probe");

	assert_eq!(Row.Element, "Store");

	assert_eq!(Row.ID, "Example_Probe");

	assert_eq!(Row.Predicate, "Example_Probe");

	assert_eq!(Row.Status, "Open");

	assert_eq!(Row.Source, "Witness!");
}

use std::path::Path;

use crate::Support::Workflow::Witness::Example;
