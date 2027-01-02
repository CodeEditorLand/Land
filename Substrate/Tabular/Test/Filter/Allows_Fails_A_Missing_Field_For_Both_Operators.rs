//! # Tabular::Test::Filter::Allows_Fails_A_Missing_Field_For_Both_Operators: allows fails a missing field for both operators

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
	.With_Capability(Carrier::Capability::Enum::Contain);

	assert!(!Allows("Missing=anything", &Row));

	assert!(!Allows("Missing!=anything", &Row));

	assert!(!Allows("Name=Example && Missing=x", &Row));

	assert!(!Allows("Measure=1", &Row));

	assert!(!Allows("Measure!=1", &Row));
}

use Tabular::Query::Filter::Allows::Fn as Allows;
