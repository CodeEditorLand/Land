//! # Syntactic::Test::Library::the_source_type_mapper_covers_every_script_extension: the source type mapper covers every script extension

#[test]
fn Fn() {
	assert!(
		SourceType::Fn::Fn(Path::new("A.ts"))
			.is_some_and(|Each| Each.is_typescript())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.tsx"))
			.is_some_and(|Each| Each.is_jsx())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.jsx"))
			.is_some_and(|Each| Each.is_jsx())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.mjs"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.cjs"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.js"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.mts"))
			.is_some_and(|Each| Each.is_typescript() && Each.is_module())
	);

	assert!(
		SourceType::Fn::Fn(Path::new("A.cts"))
			.is_some_and(|Each| Each.is_typescript() && Each.is_commonjs())
	);

	assert!(SourceType::Fn::Fn(Path::new("A.zzz")).is_none());

	use Syntactic::TypeScript::SourceType;
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
