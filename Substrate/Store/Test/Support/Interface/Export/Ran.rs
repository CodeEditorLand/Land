//! # LibraryStore::Test::Support::Interface::Export::Ran: Ran fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Ran` fixture.

/// The planned steps advanced through `Ran` only, one hook at a time.
pub fn Fn() -> Vec<LibraryStore::Workflow::Step::Type> {

	let mut Steps = Planned();

	for Hook in LibraryStore::Workflow::Procedure::Export_Handlers::Const {
		Steps = LibraryStore::Workflow::Procedure::Advance::Fn(
			&Steps,

			Hook,

			"Ran",

			&format!("d-{Hook}"),

			&format!("cmd-{Hook}"),

			&format!("gate-{Hook}"),

			"",
		)
		.expect("advances the step to Ran");
	}

	Steps
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;

use super::Planned::Fn as Planned;
