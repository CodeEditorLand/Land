//! # Composite::Test::Closure::Catalogue_Is_Valid_And_Complete

#[test]
fn Fn() {

	assert_eq!(Catalogue::Validate::Fn(), Ok(()));

	assert_eq!(Catalogue::Lookup::Count::Fn(), 48);
}

use Composite::Vocabulary::Catalogue;

use crate::Support::Manifest::Fn as Manifest;
