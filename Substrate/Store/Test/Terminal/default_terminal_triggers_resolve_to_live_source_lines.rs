//! # LibraryStore::Test::Terminal::default_terminal_triggers_resolve_to_live_source_lines: default terminal triggers resolve to live source lines
//!
//! ## Contract
//!
//! - `Fn` pins the `default_terminal_triggers_resolve_to_live_source_lines` case
//!   as authored.

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.canonicalize()
		.expect("resolves the Land root");

	let Rows = Terminal::Defaults();

	assert!(!Rows.is_empty(), "terminal defaults are declared");

	// The hard-kill row names the wrapper boundary call site, not an
	// exit-shaped call line.
	let Boundary_Only = ["HardKillCocoon"];

	let mut IDs = BTreeSet::new();

	let mut Triggers = BTreeSet::new();

	for Each in &Rows {
		assert!(
			IDs.insert(Each.ID.clone()),

			"duplicate terminal id: {}",

			Each.ID
		);

		assert!(
			Triggers.insert(Each.Trigger.clone()),

			"duplicate terminal trigger: {}",

			Each.Trigger
		);

		let Some((File, Line)) = Each.Trigger.rsplit_once(':') else {
			panic!("trigger has no path:line: {}", Each.Trigger);
		};

		let Number: usize = Line.parse().expect("trigger line is a 1-based number");

		assert!(Number > 0, "trigger line is 1-based: {}", Each.Trigger);

		let At = Root.join(File);

		let Text = std::fs::read_to_string(&At).unwrap_or_else(|Why| {
			panic!("trigger file {} does not resolve: {Why}", Each.Trigger)
		});

		let Lines: Vec<&str> = Text.lines().collect();

		assert!(
			Number <= Lines.len(),

			"trigger line {} is past the end of {File} ({} lines)",

			Each.Trigger,

			Lines.len()
		);

		let Source_Line = Lines[Number - 1];

		assert!(
			!Source_Line.trim().is_empty(),

			"trigger line is blank: {}",

			Each.Trigger
		);

		if !Boundary_Only.contains(&Each.ID.as_str()) {
			assert!(
				Is_Exit_Shaped(Source_Line),

				"trigger line is not an exit-shaped call: {} -> {}",

				Each.ID,

				Each.Trigger
			);
		}
	}
}

use std::collections::BTreeSet;

use std::path::Path;

use LibraryStore::Build::Check::Run::Boundary::Every_Exit_Is_Modelled::Is_Exit_Shaped;

use LibraryStore::Lifecycle::Terminal;
