//! # Hosted::Platform::Process::Test::Match_Command_Line_Requiring_Every_Non_Empty_Fragment: match command line requiring every non-empty fragment

#[test]
fn Fn() {
	let Fragments = vec![
		String::from("bootstrap-cocoon.js"),
		String::from("--inspect"),
		String::new(),
	];

	assert!(Command_Line_Matches(
		"node BOOTSTRAP-COCOON.JS --inspect=0",
		&Fragments,
		true
	));

	assert!(!Command_Line_Matches(
		"node BOOTSTRAP-COCOON.JS",
		&Fragments,
		true
	));

	assert!(!Command_Line_Matches(
		"node BOOTSTRAP-COCOON.JS --inspect=0",
		&Fragments,
		false
	));

	assert!(Command_Line_Matches("anything", &[String::new()], false));
}

use crate::Platform::Process::Verify::Command_Line_Matches::Fn as Command_Line_Matches;
