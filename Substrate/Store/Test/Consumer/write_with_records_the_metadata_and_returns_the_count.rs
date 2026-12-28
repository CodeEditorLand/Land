//! # LibraryStore::Test::Consumer::write_with_records_the_metadata_and_returns_the_count: write with records the metadata and returns the count
//!
//! ## Contract
//!
//! - `Fn` pins the `write_with_records_the_metadata_and_returns_the_count` case
//!   as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("write-with");

	let Store = Fixture.Store();

	assert_eq!(
		LibraryStore::Projection::Consumer::Write_With::Fn(
			&Store,

			&[Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",

				"ITerminalService",

				"vs/platform/terminal/node/terminalProcess.ts",

				"node",
			)],

			10,

			1,

			"rest:oxc:createDecorator",

			"consumers",
		)
		.expect("writes consumers with metadata"),

		1
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Read(&Store)
			.expect("reads consumers")
			.len(),

		1
	);
}

use crate::Support::{
	Projection::Consumer::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
