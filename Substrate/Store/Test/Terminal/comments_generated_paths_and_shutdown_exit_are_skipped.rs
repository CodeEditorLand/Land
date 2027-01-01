//! # LibraryStore::Test::Terminal::comments_generated_paths_and_shutdown_exit_are_skipped: comment lines, generated paths and the shutdown exit are skipped
//!
//! ## Contract
//!
//! - `Fn` pins the `comments_generated_paths_and_shutdown_exit_are_skipped`
//!   case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("terminal-skips");

	let Store = Fixture.Dir("Target").join("Knowledge.redb");

	// Leading // comment lines are not call sites.
	Fixture.File(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Run.rs",

		"// std::process::exit(1);\n\t//! ExitRequested\nfn Fn() {}\n",
	);

	// Generated tables carry trigger strings as data.
	Fixture.File(
		"Element/Mountain/Configuration/Source/Generated/Rest/Terminals.rs",

		"pub const TERMINALS: &[&str] = &[\"std::process::exit(\"];\n",
	);

	// The modelled exit funnel itself exits the process and is skipped.
	Fixture.File(
		"Element/Mountain/Configuration/Source/Binary/Shutdown/Exit.rs",

		"pub fn Fn() {\n\tstd::process::exit(0);\n}\n",
	);

	// A large source file without exit-shaped calls is scanned but adds no
	// diagnostics.
	let Padding = "x".repeat(200_000);

	Fixture.File(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Large/Run.rs",

		&format!("// {Padding}\nfn Fn() {{}}\n"),
	);

	// Positive control: an ordinary exit site is still reported.
	let Trigger = "Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs:2";

	Fixture.File(
		"Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs",

		"fn Fn() {\n\tstd::process::exit(1);\n}\n",
	);

	let Diagnostics = Check::Fn(&Store).expect("runs the exit check");

	assert_eq!(
		Diagnostics.len(),

		1,

		"only the ordinary exit site is reported: {Diagnostics:?}"
	);

	assert_eq!(Diagnostics[0].Subject, Trigger);
}

use LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Fn as Check;

use crate::Support::Shared::Fixture::Struct as Fixture;
