//! # Tabular::Test::Filter::Allows_Evaluates_Conjunctions_And_Negations

#[test]
fn Fn() {

	let Row = json!({ "count": 2, "draft": false, "sender": "alice" });

	assert!(Allows("sender=alice", &Row));

	assert!(Allows("sender!=bob", &Row));

	assert!(!Allows("sender=bob", &Row));

	assert!(!Allows("sender!=alice", &Row));

	assert!(Allows("sender=alice && draft=false", &Row));

	assert!(Allows("sender=alice && count=2 && draft!=true", &Row));

	assert!(!Allows("sender=alice && count=3", &Row));

	assert!(Allows("  sender = alice  &&  count != 3  ", &Row));
}

use serde_json::json;

use Tabular::Query::Filter::Allows::Fn as Allows;
