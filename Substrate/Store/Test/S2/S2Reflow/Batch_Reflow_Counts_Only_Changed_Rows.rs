//! # LibraryStore::Test::S2Reflow::Batch_Reflow_Counts_Only_Changed_Rows: Batch Reflow Counts Only Changed Rows
//!
//! ## Contract
//!
//! - `Fn` pins the `Batch_Reflow_Counts_Only_Changed_Rows` case as authored.

#[test]
fn Fn() {

	let Clean = S2::Family::Sequence::Defaults();

	let mut Dirty = S2::Family::Flow::Defaults().remove(0);

	Dirty.Region = String::new();

	let Outcome = S2::Address::Reflow::All::Fn(
		&Clean,

		&[Dirty],

		&S2::Family::Shape::Defaults(),
	);

	assert_eq!(Outcome.Changed, 1);

	assert_eq!(Outcome.Sequences, Clean);

	assert_eq!(Outcome.Flows[0].Region, "1000000000000000");

	assert_eq!(Outcome.Shapes, S2::Family::Shape::Defaults());
}

use std::path::Path;

use LibraryStore::Inventory::S2;
