//! # Tabular::Test::Filter::Allows_Fails_A_Missing_Field_For_Both_Operators

use serde_json::json;
use Tabular::Query::Filter::Allows::Fn as Allows;

#[test]
fn Fn() {
	let Row = json!({ "sender": "alice" });

	assert!(!Allows("missing=anything", &Row));

	assert!(!Allows("missing!=anything", &Row));

	assert!(!Allows("sender=alice && missing=x", &Row));
}
