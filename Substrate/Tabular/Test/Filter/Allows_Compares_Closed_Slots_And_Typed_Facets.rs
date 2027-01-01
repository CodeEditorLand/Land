//! # Tabular::Test::Filter::Allows_Compares_Closed_Slots_And_Typed_Facets

#[test]
fn Fn() {

	let Facet_ID = String::from("Tabular.Family.Example/Metadata");

	let mut Row = Carrier::TypeDescriptor::New(
		String::from("Tabular.Family.Example"),

		String::from("Example"),

		Carrier::TypeFamily::Enum::Structure,

		Carrier::TypeCategory::Enum::Schema,

		Carrier::MetaType::Enum::Structure,
	)
	.With_Role(Carrier::TypeRole::Enum::Container)
	.With_Capability(Carrier::Capability::Enum::Contain);

	Row.With_Facet(Carrier::Facet::From_Parts(
		Facet_ID.clone(),

		Carrier::FacetRow::Struct {
			ID:Facet_ID,

			Facet:Carrier::NoticeFacet::Enum::Metadata,

			Subject:String::from("Tabular.Family.Example"),

			Name:String::from("Schema"),

			Value:String::from("Land.Test/1"),

			Source:String::from("Tabular.Test"),

			Provenance:String::from("Tabular.Test"),

			Weight:1,
		},

		Carrier::NoticeStatus::Enum::Verified,

		String::from("Tabular"),

		Carrier::RuleFields::default(),

		Carrier::OriginFields::default(),

		Carrier::ContainerMeasure::default(),

		Carrier::ContextFields::default(),

		Carrier::LinkFields::default(),

		Carrier::AbilityFields::default(),

		Carrier::ViewFields::default(),

		Carrier::StoreFields::default(),

		Carrier::LayoutFields::default(),

		Carrier::WireFields::default(),

		Carrier::ShapeFields::default(),

		Carrier::Channel::default(),

		Carrier::NoFacets,
	));

	assert!(Allows("Status=Declared", &Row));

	assert!(Allows("Status!=Verified", &Row));

	assert!(!Allows("Status=Verified", &Row));

	assert!(!Allows("Measure=1", &Row));

	let Matching = Predicate::Type::New(vec![Predicate::Term::Facet {
		Facet:Carrier::NoticeFacet::Enum::Metadata,

		Name:String::from("Schema"),

		Operator:Predicate::Operator::Enum::Equals,

		Value:String::from("Land.Test/1"),
	}]);

	assert!(Allows_Typed(&Matching, &Row));

	let Opposite = Predicate::Type::New(vec![Predicate::Term::Facet {
		Facet:Carrier::NoticeFacet::Enum::Metadata,

		Name:String::from("Schema"),

		Operator:Predicate::Operator::Enum::Not_Equals,

		Value:String::from("Land.Test/1"),
	}]);

	assert!(!Allows_Typed(&Opposite, &Row));

	assert!(!Allows_Typed(&Predicate::Type::New(Vec::new()), &Row));
}

use Tabular::Query::Filter::Allows::Typed as Allows_Typed;

use Tabular::Query::Filter::Allows::Fn as Allows;

use Tabular::Query::Filter::Predicate;
