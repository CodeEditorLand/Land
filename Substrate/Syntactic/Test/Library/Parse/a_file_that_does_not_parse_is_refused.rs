//! # Syntactic::Test::Library::a_file_that_does_not_parse_is_refused: a file that does not parse is refused

#[test]
fn Fn() {
	let Fault = Syntactic::Rust::Fn::Fn("fn broken( {").unwrap_err();

	assert!(
		matches!(Fault, Syntactic::Fault::SyntacticFaultEnum::Parse(_)),
		"got {Fault:?}"
	);
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
