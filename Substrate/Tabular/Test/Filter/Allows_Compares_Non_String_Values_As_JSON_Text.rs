//! # Tabular::Test::Filter::Allows_Compares_Non_String_Values_As_JSON_Text

#[test]
fn Fn() {

	let Row = json!({ "count": 2, "draft": false, "nothing": null });

	assert!(Allows("count=2", &Row));

	assert!(Allows("draft=false", &Row));

	assert!(Allows("nothing=null", &Row));

	assert!(!Allows("count=two", &Row));

	assert!(!Allows("count=2", &json!("not an object")));
}

use serde_json::json;

use Tabular::Query::Filter::Allows::Fn as Allows;
