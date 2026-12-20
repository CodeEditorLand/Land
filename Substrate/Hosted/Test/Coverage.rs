//! # Hosted::Test::Coverage: Coverage.json observed-surface loading
//!
//! ## Contract
//!
//! - `Coverage::Observed` MUST extract the top-level `observed` string array
//!   leniently, ignoring non-strings, empty names and non-canonical bare names
//!   and sorting the result.
//! - `Coverage::Canonical` MUST accept only names containing `/`.
//! - `Coverage::Read_Observed` MUST read and parse a coverage file and refuse
//!   unreadable or malformed files (mechanism: `Result`).
//! - `Coverage::Observed_In` MUST read `<Dir>/Coverage.json` before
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

	let Observed:Vec<String> = Coverage::Observed(&Value).into_iter().collect();

	assert_eq!(
		Observed,

		vec![
			"ExtHostRPC/MainThreadChatAgentsShape2",

			"VSCodeAPI/comments/createCommentController"
		]
	);

	assert!(Coverage::Canonical("VSCodeAPI/languages/registerHoverProvider"));

	assert!(Coverage::Canonical("ExtHostRPC/MainThreadChatAgentsShape2"));

	assert!(Coverage::Canonical("Node/fs"));

	assert!(!Coverage::Canonical("registerHoverProvider"));

	assert!(Coverage::Observed(&serde_json::json!({})).is_empty());

	let Root = std::env::temp_dir()
		.join(format!("HostedCoverage-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let File = Root.join("Coverage.json");

	Hosted::JSON::Write(&File, &Value).unwrap();

	assert_eq!(
		Coverage::Read_Observed(&File).unwrap(),

		Coverage::Observed(&Value)
	);

	assert!(
		Coverage::Read_Observed(&Root.join("Missing.json")).is_err(),

		"missing coverage must refuse"
	);

	let Malformed = Root.join("Malformed.json");

	std::fs::write(&Malformed, "not json").unwrap();

	assert!(
		Coverage::Read_Observed(&Malformed).is_err(),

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

	assert!(Coverage::Observed_In(&Root).unwrap().is_empty());

	Hosted::JSON::Write(
		&Root.join("Target").join("Coverage.json"),

		&serde_json::json!({ "observed": ["Target/Only"] }),
	)
	.unwrap();

	let Target = Coverage::Observed_In(&Root).unwrap();

	assert!(Target.contains("Target/Only"));

	Hosted::JSON::Write(
		&Root.join("Coverage.json"),

		&serde_json::json!({ "observed": ["Root/Only"] }),
	)
	.unwrap();

	let Preferred = Coverage::Observed_In(&Root).unwrap();

	assert!(Preferred.contains("Root/Only"));

	assert!(!Preferred.contains("Target/Only"));

	let _ = std::fs::remove_dir_all(&Root);
}
