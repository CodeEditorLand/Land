//! # Hosted::ExtensionCompatibility::Test::Proposal::Declare_Proposals_Grant_And_Refuse_With_Reasons: declare proposals, grant and refuse with reasons

#[test]
fn Fn() {
	assert_eq!(
		Proposals_Of(&json!({
			"enabledApiProposals": ["b", "a", "a"]
		})),
		vec![String::from("a"), String::from("b")]
	);

	assert_eq!(
		Proposals_Of(&json!({
			"enabledApiProposals": { "a": true, "b": true }
		})),
		vec![String::from("a"), String::from("b")]
	);

	let Manifest = json!({
		"enabledApiProposals": ["workspaceFolderLocations"],
		"engines": { "vscode": "^1.80.0" },
		"name": "git",
		"publisher": "vscode",
		"version": "1.0.0"
	});

	let Parsed = crate::ExtensionManifest::Parse::Fn("git", &Manifest);

	assert_eq!(
		Declared_Proposals(&Parsed),
		vec![String::from("workspaceFolderLocations")]
	);

	assert!(
		Proposal_Allowed(
			&Parsed.EnabledAPIProposals,
			&[String::from("workspaceFolderLocations")],
			"workspaceFolderLocations"
		)
		.Is_Compatible()
	);

	assert!(
		Evaluate_Proposals(
			&Parsed.EnabledAPIProposals,
			&[],
			&[String::from("workspaceFolderLocations")]
		)
		.Refusals()
		.iter()
		.any(|Each| matches!(Each, Refusal::ProposalNotGranted { .. }))
	);

	assert!(
		Evaluate_Proposals(
			&Parsed.EnabledAPIProposals,
			&[String::from("other")],
			&[String::from("other")]
		)
		.Refusals()
		.iter()
		.any(|Each| matches!(Each, Refusal::ProposalNotDeclared { .. }))
	);
}

use serde_json::json;

use crate::ExtensionCompatibility::Answer::Refusal::Enum as Refusal;
use crate::ExtensionCompatibility::Proposal::Declared_Proposals::Fn as Declared_Proposals;
use crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn as Evaluate_Proposals;
use crate::ExtensionCompatibility::Proposal::Proposal_Allowed::Fn as Proposal_Allowed;
use crate::ExtensionCompatibility::Proposal::Proposals_Of::Fn as Proposals_Of;
