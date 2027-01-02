//! # Tabular::Test::Descriptor::Descriptor_Projects_To_Ontology_TypeDescriptor: `Descriptor::TypeDescriptor` MUST project the family declaration to one canonical Ontology `Carrier::TypeDescriptor` Container row with typed fields, slots and facets
//!
//! ## Contract
//! - `Descriptor::TypeDescriptor` MUST project the family declaration to one
//!   canonical Ontology `Carrier::TypeDescriptor` Container row: identity
//!   `Tabular.Family.<Name>`, Structure/Schema/Structure classification,
//!   Container and Subject roles, typed fields, canonical slots, a StoredIn
//!   table relation and typed facets for schema/title/projection/visibility/key
//!   mode/shard/table.
//! - The projected row MUST pass the Ontology descriptor validation.

#[test]
fn Fn() {
	let D = Fixture();

	let Type = D.TypeDescriptor();

	assert!(Type.Validate().is_ok());

	assert_eq!(Type.NoticeID, "Tabular.Family.Error");

	assert_eq!(Type.Body.Name, "Error");

	assert_eq!(Type.Body.Family, Carrier::TypeFamily::Enum::Structure);

	assert_eq!(Type.Body.Category, Carrier::TypeCategory::Enum::Schema);

	assert_eq!(Type.Body.MetaType, Carrier::MetaType::Enum::Structure);

	assert!(Type.Has_Role(Carrier::TypeRole::Enum::Container));

	assert!(Type.Has_Role(Carrier::TypeRole::Enum::Subject));

	assert!(Type.Has_Capability(Carrier::Capability::Enum::Store));

	assert_eq!(Type.Body.Fields.len(), 2);

	assert_eq!(Type.Body.Fields[0].Name, "ID");

	assert_eq!(Type.Body.Fields[1].Name, "Code");

	assert_eq!(Type.Body.Slots.len(), 3);

	assert_eq!(Type.Body.Relations.len(), 1);

	assert_eq!(
		Type.Body.Relations[0].Relation,
		Carrier::RelationKind::Enum::StoredIn
	);

	assert_eq!(Type.Body.Module, "Substrate/Store::Foundation::Error");

	assert_eq!(Type.Body.Source, "Land.Knowledge.Error/dev");

	assert_eq!(
		Type.Facet_Of(Carrier::NoticeFacet::Enum::Metadata)
			.map(|Each| Each.Body.Value.as_str()),
		Some("Land.Knowledge.Error/dev")
	);

	assert_eq!(
		Type.Facet_Of(Carrier::NoticeFacet::Enum::Knowledge)
			.map(|Each| Each.Body.Value.as_str()),
		Some("errors")
	);

	assert_eq!(
		Type.Facet_Of(Carrier::NoticeFacet::Enum::Audit)
			.map(|Each| Each.Body.Value.as_str()),
		Some("Summary")
	);

	assert_eq!(
		Type.Facet_Of(Carrier::NoticeFacet::Enum::Buffer)
			.map(|Each| Each.Body.Value.as_str()),
		Some("Error")
	);

	assert!(Type.Facets.Validate().is_ok());
}

use crate::Support::Fixture::Fn as Fixture;
