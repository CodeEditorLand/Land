//! # Hosted::ExtensionCompatibility::Test::Resolver::Combine_Engine_Platform_Proposals_And_Dependencies_In_One_Resolver: combine engine platform proposals and dependencies in one resolver

#[test]
fn Fn() {
	let Value = json!({
		"enabledApiProposals": ["proposal.a"],
		"engines": { "vscode": "^1.80.0" },
		"extensionDependencies": ["vscode.dep"],
		"main": "./out/main.js",
		"name": "ext",
		"publisher": "publisher",
		"version": "1.0.0"
	});

	let Request = Request {
		Product_Version: String::from("1.152.0"),

		Product_Date: None,

		Host_Platform: String::from("win32-x64"),

		Extension_Platform: Some(String::from("linux-x64")),

		Granted_Proposals: Vec::new(),

		Requested_Proposals: vec![String::from("proposal.a")],

		Installed_Extensions: Vec::new(),

		Builtin: false,

		Require_Engine: false,

		Check_Dependencies: true,
	};

	let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Request);

	assert!(
		Outcome.Refusals().iter().any(|Each| {
			matches!(Each, Refusal::PlatformMismatch { .. })
		})
	);

	assert!(Outcome.Refusals().iter().any(|Each| {
		matches!(Each, Refusal::ProposalNotGranted { .. })
	}));

	assert!(
		Outcome.Refusals().iter().any(|Each| {
			matches!(Each, Refusal::DependencyMissing { .. })
		})
	);

	let Compatible = Request {
		Extension_Platform: Some(String::from("universal")),

		Granted_Proposals: vec![String::from("proposal.a")],

		Installed_Extensions: vec![String::from("vscode.dep")],

		..Request.clone()
	};

	let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Compatible);

	assert_eq!(Outcome, Compatibility::Compatible);

	let Builtin = Request {
		Product_Version: String::from("1.0.0"),

		Builtin: true,

		..Request::default()
	};

	let (_, Outcome) = Parse_And_Resolve("ext", &Value, &Builtin);

	assert_eq!(Outcome, Compatibility::Compatible);
}

use serde_json::json;

use crate::ExtensionCompatibility::Answer::Compatibility::Enum as Compatibility;
use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::Resolver::Parse_And_Resolve::Fn as Parse_And_Resolve;
use crate::ExtensionCompatibility::Resolver::Request::Struct as Request;
