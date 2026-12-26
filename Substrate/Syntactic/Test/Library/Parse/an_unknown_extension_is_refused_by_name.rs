//! # Syntactic::Test::Library::an_unknown_extension_is_refused_by_name

#[test]
fn Fn() {

	let At =
		std::env::temp_dir().join(format!("syntax-{}.zzz", std::process::id()));

	std::fs::write(&At, "whatever").expect("write");

	let Fault = Syntactic::Fn::Fn(Path::new(&At)).unwrap_err();

	let _ = std::fs::remove_file(&At);

	assert_eq!(Fault, Syntactic::Fault::Enum::Unknown(String::from("zzz")));
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
