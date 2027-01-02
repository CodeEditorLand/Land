//! # Tabular::Test::Filter::Allows_Refuses_Malformed_Terms_And_Expressions: allows refuses malformed terms and expressions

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

	assert!(!Allows("Name Example", &Row));

	assert!(!Allows("Name=", &Row));

	assert!(!Allows("=Example", &Row));

	assert!(!Allows("Name!= ", &Row));

	assert!(!Allows("Name=Example &&", &Row));

	assert!(!Allows("&& Name=Example", &Row));

	assert!(!Allows("Name=Example && && ID=String", &Row));

	assert!(!Allows("", &Row));

	assert!(!Allows("   ", &Row));
}

use Tabular::Query::Filter::Allows::Fn as Allows;
