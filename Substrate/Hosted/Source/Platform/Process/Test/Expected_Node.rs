//! # Hosted::Platform::Process::Test::Expected_Node: build the shared expected-owner fixture

/// Expected-owner fixture for `node.exe` running `bootstrap-cocoon.js`.
pub(super) fn Fn() -> Expected {
	Expected {
		Image: String::from("node.exe"),

		Command_Line_Fragments: vec![String::from("bootstrap-cocoon.js")],

		Created_Before: 1_000_000,
	}
}

use crate::Platform::Process::Verify::Expected::Struct as Expected;
