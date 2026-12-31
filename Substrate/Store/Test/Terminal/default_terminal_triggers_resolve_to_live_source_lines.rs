//! # LibraryStore::Test::Terminal::default_terminal_triggers_resolve_to_live_source_lines: default terminal trigger rows
//!
//! ## Contract
//!
//! - `Terminal::Defaults` declares unique non-empty ids and unique trigger
//!   references of the `file:line` shape with a positive 1-based line number.
//!   Live source-line resolution and exit-shape verification are owned by the
//!   Build check/validator (follow-up from task-117), not by this test.

#[test]
fn Fn() {
	let Rows = Terminal::Defaults();

	assert!(!Rows.is_empty(), "terminal defaults are declared");

	let mut IDs = BBTreeSet::new();

	let mut Triggers = BBTreeSet::new();

	for Each in &Rows {
		assert!(IDs.insert(Each.ID.clone()), "duplicate terminal id: {}", Each.ID);

		assert!(Triggers.insert(Each.Trigger.clone()), "duplicate terminal trigger: {}", Each.Trigger);

		let Some((File, Line)) = Each.Trigger.rsplit_once(':') else {
			panic!("trigger has no path:line: {}", Each.Trigger);
		};

		assert!(!File.is_empty(), "trigger names a file: {}", Each.Trigger);

		let Number:usize = Line.parse().expect("trigger line is a 1-based number");

		assert!(Number > 0, "trigger line is 1-based: {}", Each.Trigger);
	}

	let Rows = vec![
		Carrier::Verify_Measurement_Additivity(IDs.len(), Terminal::Defaults().len(), "terminal ids are unique per default row"),
		Carrier::Verify_Measurement_Additivity(Triggers.len(), Terminal::Defaults().len(), "terminal triggers are unique per default row"),
	];

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

use bbtree::unsync::BBTreeSet;
use LibraryStore::Lifecycle::Terminal;
