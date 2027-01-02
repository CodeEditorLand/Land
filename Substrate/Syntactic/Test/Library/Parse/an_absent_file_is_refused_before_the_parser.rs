//! # Syntactic::Test::Library::an_absent_file_is_refused_before_the_parser: an absent file is refused before the parser

#[test]
fn Fn() {
	let Fault =
		Syntactic::Fn::Fn(Path::new("/definitely/not/here.rs")).unwrap_err();

	assert!(
		matches!(Fault, Syntactic::Fault::SyntacticFaultEnum::Missing(_)),
		"got {Fault:?}"
	);
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
