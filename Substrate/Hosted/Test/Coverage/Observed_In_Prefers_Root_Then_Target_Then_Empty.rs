//! # Hosted::Test::Coverage::Observed_In_Prefers_Root_Then_Target_Then_Empty: observed-in lookup order
//!
//! ## Contract
//!
//! - `Coverage::ObservedIn::Fn` MUST read `<Dir>/Coverage.json` before
//!   `<Dir>/Target/Coverage.json` and yield an empty set when neither exists.

/// `Coverage::ObservedIn::Fn` prefers the root file, then the target file, then
/// an empty set.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn("HostedCoverageDir");

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	assert!(Coverage::ObservedIn::Fn(&Root).unwrap().is_empty());

	Hosted::JSON::Write::Fn(
		&Root.join("Target").join("Coverage.json"),

		&serde_json::json!({ "observed": ["Target/Only"] }),
	)
	.unwrap();

	assert!(Coverage::ObservedIn::Fn(&Root).unwrap().contains("Target/Only"));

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

use Hosted::Coverage;
