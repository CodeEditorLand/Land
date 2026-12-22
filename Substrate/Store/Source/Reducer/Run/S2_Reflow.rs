//! # Store::Reducer::Run::S2_Reflow: reflow S2 sequences, flows and shapes
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: reads the S2 sequences, flows
//!   and shapes, runs `S2::Reflow::All`, writes all three tables back and
//!   reports the changed count.
//!
//! ## Limits
//!
//! - Runs inside the caller's transaction (`Family::Txn`).

use std::path::Path;

/// Reflow S2 sequences, flows and shapes.
pub fn Fn(Store:&Path) -> Result<String, String> {
	let Sequences = crate::S2::Sequence::Read(Store)?;

	let Flows = crate::S2::Flow::Read(Store)?;

	let Shapes = crate::S2::Shape::Read(Store)?;

	let Outcome =
		crate::S2::Reflow::All(&Sequences, &Flows, &Shapes);

	crate::S2::Sequence::Write(Store, &Outcome.Sequences)?;

	crate::S2::Flow::Write(Store, &Outcome.Flows)?;

	crate::S2::Shape::Write(Store, &Outcome.Shapes)?;

	Ok(format!(
		"reduce S2::Reflow -> {} row(s) changed",
		Outcome.Changed
	))
}
