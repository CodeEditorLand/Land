//! # Tabular::Test::Filter::Allows_Evaluates_Conjunctions_And_Negations: allows evaluates conjunctions and negations

#[test]
fn Fn() {
	let Row = Carrier::TypeDescriptor::New(
		String::from("Tabular.Family.Example"),
		String::from("Example"),
		Carrier::TypeFamily::Enum::Structure,
		Carrier::TypeCategory::Enum::Schema,
		Carrier::MetaType::Enum::Structure,
	)
	.With_Role(Carrier::TypeRole::Enum::Container)
	.With_Capability(Carrier::Capability::Enum::Contain)
	.With_Field(Carrier::TypeField {
		Name: String::from("ID"),

		Type: String::from("String"),

		Role: Carrier::TypeRole::Enum::Subject,

		Required: true,

		Cardinality: 1,

		Facet: Carrier::NoticeFacet::Enum::Metadata,
	});

	assert!(Allows("Identity=Tabular.Family.Example", &Row));

	assert!(Allows("Name=Example", &Row));

	assert!(Allows("Status=Declared", &Row));

	assert!(Allows("ID=String", &Row));

	assert!(Allows("ID!=Number", &Row));

	assert!(!Allows("ID=Number", &Row));

	assert!(Allows("Name=Example && Status=Declared && ID!=Number", &Row));

	assert!(!Allows("Name=Example && ID=Number", &Row));

	assert!(Allows("  Name = Example  &&  ID != Number  ", &Row));
}

use Tabular::Query::Filter::Allows::Fn as Allows;
