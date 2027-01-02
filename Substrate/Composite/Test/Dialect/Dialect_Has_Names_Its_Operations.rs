//! # Composite::Test::Dialect::Dialect_Has_Names_Its_Operations: dialect has names for its operations and refuses unknown ones

#[test]
fn Fn() {
	let Each = Sample();

	assert!(Each.Has("capability"));

	assert!(Each.Has("material"));

	assert!(!Each.Has("widget"));
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::{Expected::Fn as Expected, Sample::Fn as Sample};
