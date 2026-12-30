//! # LibraryStore::Test::Terminal::cocoon_exit_sites_are_scanned_and_modelled: Cocoon exit sites are scanned and modelled
//!
//! ## Contract
//!
//! - `Fn` pins the `cocoon_exit_sites_are_scanned_and_modelled` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("terminal-cocoon");

	let Store = Fixture.Dir("Target").join("Knowledge.redb");

	let Trigger = "Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts:2";

	Fixture.File(
		"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts",

		"const Fn = () => {\n\tprocess.exit(0);\n};\n",
	);

	let Diagnostics = Check::Fn(&Store).expect("runs the exit check");

	assert_eq!(
		Diagnostics.len(),

		1,

		"Cocoon exit sites are scanned: {Diagnostics:?}"
	);

	assert_eq!(Diagnostics[0].Subject, Trigger);

	Terminal::Write(
		&Store,

		&[Row(
			"CocoonMainExit",

			"Cocoon",

			"Shutdown",

			Trigger,

			"0",

			&[],
		)],
	)
	.expect("writes the Cocoon terminal");

	let Cleared = Check::Fn(&Store).expect("runs the exit check");

	assert!(
		Cleared.is_empty(),

		"the Cocoon trigger clears the diagnostic: {Cleared:?}"
	);
}

use LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Fn as Check;

use LibraryStore::Lifecycle::Terminal;

use crate::Support::{
	Lifecycle::Terminal::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
