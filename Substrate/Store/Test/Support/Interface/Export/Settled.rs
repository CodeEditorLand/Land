//! # LibraryStore::Test::Support::Interface::Export::Settled: Settled fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Settled` fixture.

/// The planned steps advanced through `Ran` to `Settled`, one hook at a time.
pub fn Fn() -> Vec<LibraryStore::Workflow::Step::Type> {

	let mut Steps = Planned();

	for Hook in LibraryStore::Workflow::Procedure::Export_Handlers::Const {
		let Ran = LibraryStore::Workflow::Procedure::Advance::Fn(
			&Steps,

			Hook,

			"Ran",

			&format!("ran-{Hook}"),

			&format!("cmd-{Hook}"),

			&format!("gate-{Hook}"),

			&format!("r-{Hook}"),
		)
		.expect("advances the step to Ran");

		Steps = LibraryStore::Workflow::Procedure::Advance::Fn(
			&Ran,

			Hook,

			"Settled",

			&format!("settled-{Hook}"),

			&format!("cmd-{Hook}"),

			&format!("gate-{Hook}"),

			&format!("r-{Hook}"),
		)
		.expect("advances the step to Settled");
	}

	Steps
}

use crate::Support::Shared::Fixture::SharedFixture as Fixture;

use super::Planned::Fn as Planned;
