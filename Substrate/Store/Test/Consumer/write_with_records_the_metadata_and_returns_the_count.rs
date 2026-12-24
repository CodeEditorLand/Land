//! # LibraryStore::Test::Consumer::write_with_records_the_metadata_and_returns_the_count: write with records the metadata and returns the count
//!
//! ## Contract
//!
//! - `Fn` pins the `write_with_records_the_metadata_and_returns_the_count` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Projection::Consumer::Row::Fn as Row;

#[test]
fn Fn() {
	let Fixture = Fixture::New("write-with");

	let Store = Fixture.Store();

	let One = Row(
		"terminalService@vs/platform/terminal/common/terminal.ts",
		"ITerminalService",
		"vs/platform/terminal/node/terminalProcess.ts",
		"node",
	);

	let Count = LibraryStore::Projection::Consumer::Write_With::Fn(
		&Store,
		&[One],
		10,
		1,
		"rest:oxc:createDecorator",
		"consumers",
	)
	.expect("writes consumers with metadata");

	assert_eq!(Count, 1);

	let Rows = LibraryStore::Projection::Consumer::Read(&Store).expect("reads consumers");

	assert_eq!(Rows.len(), 1);
}
