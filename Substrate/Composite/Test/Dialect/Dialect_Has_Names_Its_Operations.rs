//! # Composite::Test::Dialect::Dialect_Has_Names_Its_Operations

use Composite::Vocabulary::{Dialect::Dialect::Struct as Dialect, Version::Version::Struct as Version};

use crate::Support::Sample::Fn as Sample;
use crate::Support::Expected::Fn as Expected;

#[test]
fn Fn() {
	let Each = Sample();

	assert!(Each.Has("capability"));

	assert!(Each.Has("material"));

	assert!(!Each.Has("widget"));
}
