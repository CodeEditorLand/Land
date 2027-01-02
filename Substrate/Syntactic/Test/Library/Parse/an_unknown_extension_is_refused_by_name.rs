//! # Syntactic::Test::Library::an_unknown_extension_is_refused_by_name: an unknown extension is refused by name

#[test]
fn Fn() {
	let At = TestSupport::Scratch::File::Fn("syntax", "unknown", "zzz");

	std::fs::write(&At, "whatever").expect("write");

	let Fault = Syntactic::Fn::Fn(Path::new(&At)).unwrap_err();

	TestSupport::Scratch::Clean::Fn(&At);

	assert_eq!(
		Fault,
		Syntactic::Fault::SyntacticFaultEnum::Unknown(String::from("zzz"))
	);
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
