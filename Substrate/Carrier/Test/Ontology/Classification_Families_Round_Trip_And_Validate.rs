//! # Carrier::Test::Ontology::Classification_Families_Round_Trip_And_Validate: classification contract
//!
//! ## Contract
//!
//! - TypeFamily, TypeCategory, MetaType, TypeRole, Capability and Slot are
//!   closed: every label round-trips through From_Str, labels are unique, and
//!   unknown/empty labels refuse.
//! - Family and MetaType map 1:1 by domain; every family's default category and
//!   meta-type validate together.
//! - Category/meta-type mismatches against the declared family refuse.
//! - Structure family carries Container (Structure role) and Information family
//!   carries Notice (Information role); capabilities map to their canonical
//!   roles and mark structure/communication capabilities.

use std::collections::BTreeSet;

use Carrier::{
	Capability,
	MetaType,
	Ontology::Validation::Validate_Classification,
	Slot,
	TypeCategory,
	TypeFamily,
	TypeRole,
};

fn Round_Trip<T: Copy + std::fmt::Debug + PartialEq>(
	All: &[T],

	Label: impl Fn(T) -> &'static str,

	Parse: impl Fn(&str) -> Option<T>,
) {
	let mut Labels = BTreeSet::new();

	for Value in All {
		let Text = Label(*Value);

		assert_eq!(Parse(Text), Some(*Value));

		assert!(Labels.insert(Text));
	}

	assert_eq!(Parse(""), None);

	assert_eq!(Parse("Unknown"), None);
}

#[test]
fn Round_Trip_And_Validate_Classification_Families() {
	Round_Trip(
		TypeFamily::Enum::ALL,
		|Value| Value.As_Str(),
		TypeFamily::Enum::From_Str,
	);

	Round_Trip(
		TypeCategory::Enum::ALL,
		|Value| Value.As_Str(),
		TypeCategory::Enum::From_Str,
	);

	Round_Trip(
		MetaType::Enum::ALL,
		|Value| Value.As_Str(),
		MetaType::Enum::From_Str,
	);

	Round_Trip(
		TypeRole::Enum::ALL,
		|Value| Value.As_Str(),
		TypeRole::Enum::From_Str,
	);

	Round_Trip(
		Capability::Enum::ALL,
		|Value| Value.As_Str(),
		Capability::Enum::From_Str,
	);

	Round_Trip(Slot::Enum::ALL, |Value| Value.As_Str(), Slot::Enum::From_Str);

	for Family in TypeFamily::Enum::ALL {
		assert_eq!(Family.MetaType().Family(), *Family);

		assert_eq!(Family.Default_Category().Family(), *Family);

		assert!(
			Validate_Classification(
				*Family,
				Family.Default_Category(),
				Family.MetaType()
			)
			.is_ok()
		);
	}

	for Meta in MetaType::Enum::ALL {
		assert_eq!(Meta.Family().MetaType(), *Meta);

		assert_eq!(Meta.Category().Family(), Meta.Family());
	}

	assert!(
		Validate_Classification(
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure
		)
		.is_ok()
	);

	assert!(
		Validate_Classification(
			TypeFamily::Enum::Information,
			TypeCategory::Enum::Notice,
			MetaType::Enum::Information
		)
		.is_ok()
	);

	assert!(
		Validate_Classification(
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Entity,
			MetaType::Enum::Structure
		)
		.is_err()
	);

	assert!(
		Validate_Classification(
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Entity
		)
		.is_err()
	);

	assert!(TypeCategory::Enum::Container.Is_Structure());

	assert!(!TypeCategory::Enum::Container.Is_Information());

	assert!(TypeCategory::Enum::Notice.Is_Information());

	assert!(!TypeCategory::Enum::Notice.Is_Structure());

	assert_eq!(Capability::Enum::Contain.Role(), TypeRole::Enum::Container);

	assert_eq!(Capability::Enum::Notify.Role(), TypeRole::Enum::Communicator);

	assert_eq!(Capability::Enum::Observe.Role(), TypeRole::Enum::Observer);

	assert!(Capability::Enum::Contain.Is_Structure());

	assert!(!Capability::Enum::Contain.Is_Communication());

	assert!(Capability::Enum::Notify.Is_Communication());

	assert!(!Capability::Enum::Notify.Is_Structure());
}
