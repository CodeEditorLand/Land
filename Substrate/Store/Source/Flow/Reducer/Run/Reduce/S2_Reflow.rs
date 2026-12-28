//! # LibraryStore::Flow::Reducer::Run::Reduce::S2_Reflow: reflow S2 sequences, flows and shapes
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the S2 sequences, flows and
//!   shapes, runs `S2::Address::Reflow::All`, writes all three tables back and
//!   reports the changed count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

/// Reflow S2 sequences, flows and shapes.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Sequences = crate::Inventory::S2::Family::Sequence::Read(Store)?;

	let Flows = crate::Inventory::S2::Family::Flow::Read(Store)?;

	let Shapes = crate::Inventory::S2::Family::Shape::Read(Store)?;

	let Outcome = crate::Inventory::S2::Address::Reflow::All::Fn(
		&Sequences, &Flows, &Shapes,
	);

	crate::Inventory::S2::Family::Sequence::Write(Store, &Outcome.Sequences)?;

	crate::Inventory::S2::Family::Flow::Write(Store, &Outcome.Flows)?;

	crate::Inventory::S2::Family::Shape::Write(Store, &Outcome.Shapes)?;

	Ok(format!("reduce S2::Reflow -> {} row(s) changed", Outcome.Changed))
}

use std::path::Path;
