//! # Tabular::Test::Filter::Allows_Refuses_Malformed_Terms_And_Expressions

#[test]
fn Fn() {

	let Row = json!({ "sender": "alice" });

	assert!(!Allows("sender alice", &Row));

	assert!(!Allows("sender=", &Row));

	assert!(!Allows("=alice", &Row));

	assert!(!Allows("sender!= ", &Row));

	assert!(!Allows("sender=alice &&", &Row));

	assert!(!Allows("&& sender=alice", &Row));

	assert!(!Allows("sender=alice && && draft=false", &Row));

	assert!(!Allows("", &Row));

	assert!(!Allows("   ", &Row));
}

use serde_json::json;

use Tabular::Query::Filter::Allows::Fn as Allows;
