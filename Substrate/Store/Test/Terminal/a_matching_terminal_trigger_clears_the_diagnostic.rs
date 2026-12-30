//! # LibraryStore::Test::Terminal::a_matching_terminal_trigger_clears_the_diagnostic: a matching Terminal trigger clears the diagnostic
//!
//! ## Contract
//!
//! - `Fn` pins the `a_matching_terminal_trigger_clears_the_diagnostic` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("terminal-matching");

	let Store = Fixture.Dir("Target").join("Knowledge.redb");

	let Trigger = "Element/SideCar/Configuration/Source/Serve.rs:3";

	Fixture.File(
		"Element/SideCar/Configuration/Source/Serve.rs",

		"fn main() {\n\tlet Cause = 1;\n\tstd::process::exit(1);\n}\n",
	);

	let Before = Check::Fn(&Store).expect("runs the exit check");

	assert_eq!(Before.len(), 1, "one unmodelled site: {Before:?}");

	assert_eq!(Before[0].Subject, Trigger);

	// A row naming another line of the same file does not clear the site.
	Terminal::Write(
		&Store,

		&[Row(
			"WrongLineExit",

			"SideCar",

			"ExitCode",

			"Element/SideCar/Configuration/Source/Serve.rs:2",

			"1",

			&[],
		)],
	)
	.expect("writes the non-matching terminal");

	let Still = Check::Fn(&Store).expect("runs the exit check");

	assert_eq!(
		Still.len(),

		1,

		"a non-matching trigger leaves the diagnostic: {Still:?}"
	);

	assert_eq!(Still[0].Subject, Trigger);

	// The exact path:line trigger clears the diagnostic.
	Terminal::Write(
		&Store,

		&[Row(
			"ServeExit",

			"SideCar",

			"ExitCode",

			Trigger,

			"1",

			&[],
		)],
	)
	.expect("writes the matching terminal");

	let After = Check::Fn(&Store).expect("runs the exit check");

	assert!(
		After.is_empty(),

		"a matching trigger clears the diagnostic: {After:?}"
	);
}

use LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Fn as Check;

use LibraryStore::Lifecycle::Terminal;

use crate::Support::{
	Lifecycle::Terminal::Row::Fn as Row,
	Shared::Fixture::Struct as Fixture,
};
