//! # Hosted::Test::Coverage::Observed_Reads_Top_Level_Array_And_Refuses_Malformed: observed array loading
//!
//! ## Contract
//!
//! - `Coverage::Observed::Fn` MUST extract the top-level `observed` string
//!   array leniently, ignoring non-strings, empty names and non-canonical bare
//!   names and sorting the result.
//! - `Coverage::Canonical::Fn` MUST accept only names containing `/`.
//! - `Coverage::ReadObserved::Fn` MUST read and parse a coverage file and
//!   refuse unreadable or malformed files (mechanism: `Result`).

/// `Coverage::Observed::Fn`, `Canonical::Fn` and `ReadObserved::Fn` load and
/// validate a coverage file.
#[test]
fn Fn() {

	let Value = serde_json::json!({
		"observed": [
			"VSCodeAPI/comments/createCommentController",
			"ExtHostRPC/MainThreadChatAgentsShape2",
			"",
			1,
			"registerHoverProvider",
			"VSCodeAPI/comments/createCommentController"
		],
		"route": { "observed": ["ignored"] }
	});

	let Observed:Vec<String> =
		Coverage::Observed::Fn(&Value).into_iter().collect();

	assert_eq!(
		Observed,

		vec![
			"ExtHostRPC/MainThreadChatAgentsShape2",

			"VSCodeAPI/comments/createCommentController"
		]
	);

	assert!(Coverage::Canonical::Fn(
		"VSCodeAPI/languages/registerHoverProvider"
	));

	assert!(Coverage::Canonical::Fn("ExtHostRPC/MainThreadChatAgentsShape2"));

	assert!(Coverage::Canonical::Fn("Node/fs"));

	assert!(!Coverage::Canonical::Fn("registerHoverProvider"));

	assert!(Coverage::Observed::Fn(&serde_json::json!({})).is_empty());

	let Root = crate::Support::Root::Fn("HostedCoverage");

	let File = Root.join("Coverage.json");

	Hosted::JSON::Write::Fn(&File, &Value).unwrap();

	assert_eq!(
		Coverage::ReadObserved::Fn(&File).unwrap(),

		Coverage::Observed::Fn(&Value)
	);

	assert!(
		Coverage::ReadObserved::Fn(&Root.join("Missing.json")).is_err(),

		"missing coverage must refuse"
	);

	let Malformed = Root.join("Malformed.json");

	std::fs::write(&Malformed, "not json").unwrap();

	assert!(
		Coverage::ReadObserved::Fn(&Malformed).is_err(),

		"malformed coverage must refuse"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Coverage;
