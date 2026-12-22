//! # Hosted::Test::Coverage: Coverage.json observed-surface loading
//!
//! ## Contract
//!
//! - `Coverage::Observed::Fn` MUST extract the top-level `observed` string
//!   array leniently, ignoring non-strings, empty names and non-canonical bare
//!   names and sorting the result.
//! - `Coverage::Canonical::Fn` MUST accept only names containing `/`.
//! - `Coverage::ReadObserved::Fn` MUST read and parse a coverage file and
//!   refuse unreadable or malformed files (mechanism: `Result`).
//! - `Coverage::ObservedIn::Fn` MUST read `<Dir>/Coverage.json` before
//!   `<Dir>/Target/Coverage.json` and yield an empty set when neither exists.
//!
//! ## Limits
//!
//! - Uses a temporary directory keyed by process id and removes it at the end;
//!   a panic leaves it behind.
//! - Does not cover route/gap keys or concurrent writers.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Coverage;

#[test]
fn Observed_Reads_Top_Level_Array_And_Refuses_Malformed() {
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

	let Root = std::env::temp_dir()
		.join(format!("HostedCoverage-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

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

#[test]
fn Observed_In_Prefers_Root_Then_Target_Then_Empty() {
	let Root = std::env::temp_dir()
		.join(format!("HostedCoverageDir-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	assert!(Coverage::ObservedIn::Fn(&Root).unwrap().is_empty());

	Hosted::JSON::Write::Fn(
		&Root.join("Target").join("Coverage.json"),
		&serde_json::json!({ "observed": ["Target/Only"] }),
	)
	.unwrap();

	let Target = Coverage::ObservedIn::Fn(&Root).unwrap();

	assert!(Target.contains("Target/Only"));

	Hosted::JSON::Write::Fn(
		&Root.join("Coverage.json"),
		&serde_json::json!({ "observed": ["Root/Only"] }),
	)
	.unwrap();

	let Preferred = Coverage::ObservedIn::Fn(&Root).unwrap();

	assert!(Preferred.contains("Root/Only"));

	assert!(!Preferred.contains("Target/Only"));

	let _ = std::fs::remove_dir_all(&Root);
}
