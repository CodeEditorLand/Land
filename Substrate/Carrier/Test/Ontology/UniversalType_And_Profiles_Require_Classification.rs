//! # Carrier::Test::Ontology::UniversalType_And_Profiles_Require_Classification: metadata view contract
//!
//! ## Contract
//!
//! - `UniversalType::New(Descriptor)` uses the descriptor TypeID as its
//!   identity and copies roles/capabilities; With_Role/With_Capability extend
//!   idempotently; Descriptor_Of is `Some` for a resolved view.
//! - Validation refuses a UniversalType without a descriptor, roles or
//!   capabilities (L7 absence is Option, never an implicit fallback).
//! - `CapabilityProfile` validates non-empty roles and capabilities; Container
//!   and Notice profiles are valid and carry their family roles/capabilities.

use Carrier::{
	Capability,
	CapabilityProfile,
	MetaType,
	Ontology::Capabilities,
	TypeCategory,
	TypeDescriptor,
	TypeFamily,
	TypeRole,
	UniversalType,
	UniversalTypeRow,
};

fn Descriptor() -> TypeDescriptor {
	TypeDescriptor::New(
		String::from("Type:Container"),
		String::from("Container"),
		TypeFamily::Enum::Structure,
		TypeCategory::Enum::Container,
		MetaType::Enum::Structure,
	)
	.With_Role(TypeRole::Enum::Container)
	.With_Capability(Capability::Enum::Contain)
}

#[test]
fn Require_Classification_For_Universal_Type_And_Profiles() {
	let Descriptor = Descriptor();

	let View = UniversalType::New(Descriptor.clone());

	assert_eq!(View.NoticeID, "Type:Container");

	assert!(View.Descriptor_Of().is_some());

	assert!(View.Has_Role(TypeRole::Enum::Container));

	assert!(View.Has_Capability(Capability::Enum::Contain));

	assert!(View.Validate().is_ok());

	let Extended = View
		.clone()
		.With_Role(TypeRole::Enum::Subject)
		.With_Role(TypeRole::Enum::Subject)
		.With_Capability(Capability::Enum::Notify)
		.With_Capability(Capability::Enum::Notify);

	assert_eq!(Extended.Body.Roles.len(), 2);

	assert_eq!(Extended.Body.Capabilities.len(), 2);

	assert!(Extended.Has_Role(TypeRole::Enum::Subject));

	assert!(Extended.Has_Capability(Capability::Enum::Notify));

	assert!(Extended.Validate().is_ok());

	let Empty = UniversalType::From_Body(
		String::from("Universal:empty"),
		UniversalTypeRow::Struct::default(),
	);

	assert!(Empty.Validate().is_err());

	let mut Without_Descriptor = UniversalType::New(Descriptor.clone());

	Without_Descriptor.Body.Descriptor = None;

	assert!(Without_Descriptor.Validate().is_err());

	let mut Without_Roles = UniversalType::New(Descriptor.clone());

	Without_Roles.Body.Roles.clear();

	assert!(Without_Roles.Validate().is_err());

	let mut Without_Capabilities = UniversalType::New(Descriptor.clone());

	Without_Capabilities.Body.Capabilities.clear();

	assert!(Without_Capabilities.Validate().is_err());

	let Empty_Profile = CapabilityProfile::Struct::New();

	assert!(!Empty_Profile.Has_Role(TypeRole::Enum::Container));

	assert!(Empty_Profile.Validate().is_err());

	let Profile = CapabilityProfile::Struct::New()
		.With_Role(TypeRole::Enum::Container)
		.With_Role(TypeRole::Enum::Container)
		.With_Capability(Capability::Enum::Contain)
		.With_Capability(Capability::Enum::Contain);

	assert_eq!(Profile.Roles.len(), 1);

	assert_eq!(Profile.Capabilities.len(), 1);

	assert!(Profile.Has_Role(TypeRole::Enum::Container));

	assert!(Profile.Has_Capability(Capability::Enum::Contain));

	assert!(Profile.Validate().is_ok());

	assert!(
		CapabilityProfile::Struct::New()
			.With_Role(TypeRole::Enum::Container)
			.Validate()
			.is_err()
	);

	assert!(
		CapabilityProfile::Struct::New()
			.With_Capability(Capability::Enum::Contain)
			.Validate()
			.is_err()
	);

	let Container_Profile = Capabilities::Container_Profile();

	assert!(Container_Profile.Validate().is_ok());

	assert!(Container_Profile.Has_Role(TypeRole::Enum::Container));

	assert!(Container_Profile.Has_Capability(Capability::Enum::Contain));

	let Notice_Profile = Capabilities::Notice_Profile();

	assert!(Notice_Profile.Validate().is_ok());

	assert!(Notice_Profile.Has_Role(TypeRole::Enum::Subject));

	assert!(Notice_Profile.Has_Capability(Capability::Enum::Notify));
}
