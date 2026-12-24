//! # LibraryStore::Test::S2Reflow::Flows_And_Shapes_Reflow_The_Same_Way: Flows And Shapes Reflow The Same Way
//!
//! ## Contract
//!
//! - `Fn` pins the `Flows_And_Shapes_Reflow_The_Same_Way` case as authored.

use std::path::Path;
use LibraryStore::Inventory::S2;
use crate::Support::Inventory::S2Reflow::Root::Const as Root;
use crate::Support::Inventory::S2Reflow::Child::Const as Child;

#[test]
fn Fn() {
	let mut Flow = S2::Family::Flow::Defaults().remove(0);

	Flow.Path = format!("{Root}>{Child}");

	Flow.Region = String::new();

	assert_eq!(S2::Address::Reflow::Stale_Flows::Fn(&[Flow.clone()]).len(), 1);

	let Flow = S2::Address::Reflow::Flow::Fn(&Flow);

	assert_eq!(Flow.Region, "0c00000000000000,1000000000000000");

	assert!(S2::Family::Flow::Validate(Path::new(""), &Flow).is_ok());

	let mut Shape = S2::Family::Shape::Defaults().remove(0);

	Shape.Path = format!("{Root}>{Child}");

	Shape.Region = String::new();

	let Shape = S2::Address::Reflow::Shape::Fn(&Shape);

	assert_eq!(Shape.Region, "0c00000000000000,1000000000000000");

	assert!(S2::Family::Shape::Validate(Path::new(""), &Shape).is_ok());
}
