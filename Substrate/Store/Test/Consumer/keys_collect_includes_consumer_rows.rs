//! # LibraryStore::Test::Consumer::keys_collect_includes_consumer_rows: keys collect includes consumer rows
//!
//! ## Contract
//!
//! - `Fn` pins the `keys_collect_includes_consumer_rows` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Projection::Consumer::Row::Fn as Row;

#[test]
fn Fn() {
	let Fixture = Fixture::New("keys");

	let Store = Fixture.Store();

	let One = Row(
		"terminalService@vs/platform/terminal/common/terminal.ts",
		"ITerminalService",
		"vs/platform/terminal/node/terminalProcess.ts",
		"node",
	);

	LibraryStore::Projection::Consumer::Write(&Store, &[One]).expect("writes the consumer");

	let Keys = LibraryStore::Inventory::Key::Collect(&Store).expect("collects keys");

	let Consumer_Keys:Vec<&LibraryStore::Inventory::Key::Type> =
		Keys.iter().filter(|Each| Each.Family == "Consumer").collect();

	assert_eq!(
		Consumer_Keys.len(),
		1,
		"one consumer key is collected: {Consumer_Keys:?}"
	);

	assert!(
		Consumer_Keys[0].ID.contains(
			"terminalService@vs/platform/terminal/common/terminal.ts"
		)
	);
}
