//! # LibraryStore::Test::Terminal::an_unmodelled_exit_is_reported_at_its_path_and_line: an unmodelled exit is reported at its path and line
//!
//! ## Contract
//!
//! - `Fn` pins the `an_unmodelled_exit_is_reported_at_its_path_and_line` case as
//!   authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("terminal-unmodelled");

	let Store = Fixture.Dir("Target").join("Knowledge.redb");

	Fixture.File(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		"fn Fn() {\n\tstd::process::exit(1);\n}\n",
	);

	let Diagnostics = Check::Fn(&Store).expect("runs the exit check");

	assert_eq!(
		Diagnostics.len(),

		1,

		"one unmodelled site is reported: {Diagnostics:?}"
	);

	assert_eq!(Diagnostics[0].Check, "Every_Exit_Is_Modelled");

	assert_eq!(Diagnostics[0].Severity, "Error");

	assert_eq!(
		Diagnostics[0].Subject,

		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:2"
	);

	assert!(
		Diagnostics[0]
			.Message
			.contains("exit boundary is not modelled"),

		"the diagnostic explains the missing Terminal row: {}",

		Diagnostics[0].Message
	);
}

use LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Fn as Check;

use crate::Support::Shared::Fixture::Struct as Fixture;
