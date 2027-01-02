//! # Hosted::ExtensionCompatibility::Test::Version::Preserve_Marketplace_And_Placement_Rules_In_Version_Ordering: preserve marketplace and placement rules in version ordering

#[test]
fn Fn() {
	assert_eq!(Compare_Version("1.10.0", "1.9.0"), Ordering::Greater);

	assert_eq!(Compare_Version("2.0.0", "2.0.0-beta"), Ordering::Greater);

	assert_eq!(
		Compare_Version("2.0.0-beta.2", "2.0.0-beta.10"),
		Ordering::Less
	);

	assert_eq!(Compare_Version("1.0.0", "1.0.0"), Ordering::Equal);

	assert!(Is_PreRelease("1.2.3-beta.1"));

	assert!(!Is_PreRelease("1.2.3+build"));

	assert_eq!(Version_Order("0.0.2-205", "0.0.2-206"), Ordering::Less);

	assert_eq!(Version_Order("1.0.0", "1.0.0-rc.1"), Ordering::Greater);

	assert_eq!(Parse_Version_Core("1.2.3-beta"), Some((1, 2, 3)));

	assert!(Is_Valid_Semantic_Version("1.2.3-beta+build"));

	assert!(!Is_Valid_Semantic_Version("1.2"));
}

use std::cmp::Ordering;

use crate::ExtensionCompatibility::Range::Version_Order::Fn as Version_Order;
use crate::ExtensionCompatibility::Version::Compare_Version::Fn as Compare_Version;
use crate::ExtensionCompatibility::Version::Is_PreRelease::Fn as Is_PreRelease;
use crate::ExtensionCompatibility::Version::Is_Valid_Semantic_Version::Fn as Is_Valid_Semantic_Version;
use crate::ExtensionCompatibility::Version::Parse_Version_Core::Fn as Parse_Version_Core;
