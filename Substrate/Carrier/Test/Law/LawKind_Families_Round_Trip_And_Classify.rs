//! # Carrier::Test::Law::LawKind_Families_Round_Trip_And_Classify: closed law family contract
//!
//! ## Contract
//!
//! - Law codes round-trip through From_Str, are unique, and unknown/empty codes
//!   refuse.
//! - Every law has a non-empty Name and Statement and belongs to exactly one
//!   closed family.
//! - Family matches the canonical code prefix (C carrier, L graph/container, N
//!   nesting).
//! - Every family declares at least one law and family labels round-trip.

use std::collections::BTreeSet;

use Carrier::{LawFamily, LawKind};

#[test]
fn Round_Trip_Law_Kind_Codes_And_Families() {
	let mut Codes = BTreeSet::new();

	let mut Families = BTreeSet::new();

	for Law in LawKind::Enum::ALL {
		let Code = Law.As_Str();

		assert_eq!(LawKind::Enum::From_Str(Code), Some(*Law));

		assert!(Codes.insert(Code), "law code {Code} must be unique");

		assert!(!Law.Name().is_empty());

		assert!(!Law.Statement().is_empty());

		assert!(Families.insert(Law.Family()));

		match Law.Family() {
			LawFamily::Enum::Carrier => assert!(Code.starts_with('C')),

			LawFamily::Enum::Graph => assert!(Code.starts_with('L')),

			LawFamily::Enum::Nesting => assert!(Code.starts_with('N')),

			LawFamily::Enum::Alembic => assert!(Code.starts_with('A')),
		}
	}

	assert!(!Codes.is_empty());

	assert_eq!(LawKind::Enum::From_Str(""), None);

	assert_eq!(LawKind::Enum::From_Str("Unknown"), None);

	assert_eq!(LawKind::Enum::default(), LawKind::Enum::CarrierSortTyping);

	for Family in LawFamily::Enum::ALL {
		assert_eq!(LawFamily::Enum::From_Str(Family.As_Str()), Some(*Family));

		assert!(LawKind::Enum::ALL.iter().any(|Law| Law.Family() == *Family));

		assert!(Families.contains(Family));
	}

	assert_eq!(LawFamily::Enum::From_Str(""), None);

	assert_eq!(LawFamily::Enum::From_Str("Unknown"), None);
}
