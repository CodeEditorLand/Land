//! # LibraryStore::Inventory::S2::Address::Gate::Run: read the five S2 tables from the store and run the closure check

/// Read the five S2 tables from the store and run the closure check.
pub fn Fn(Store: &Path) -> Result<Vec<String>, String> {
	let Shapes = S2::Family::Shape::Read(Store)?;

	let Invocations = S2::Family::Invocation::Read(Store)?;

	let Sequences = S2::Family::Sequence::Read(Store)?;

	let Flows = S2::Family::Flow::Read(Store)?;

	let Policies = S2::Family::Policy::Read(Store)?;

	Ok(Check::Fn(&Shapes, &Invocations, &Sequences, &Flows, &Policies))
}

use super::*;
