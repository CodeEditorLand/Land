//! # Hosted::Authorization::Test: authorization evaluator gates
//!
//! ## Contract
//!
//! - Every policy source participates: manifest permissions, profile
//!   capabilities, workspace trust, user consent, VSIX signature trust, webview
//!   CSP and Tauri command/permission capabilities.
//! - Aggregation is deterministic: refusal wins over prompt, the first refusal
//!   in requirement order is reported, and the first prompt is reported when
//!   nothing refuses.
//! - `Read_Manifest` projects `capabilities.permissions` and both
//!   workspace-support shapes without changing the manifest; API proposal
//!   declaration/grant decisions are owned by `Hosted::ExtensionCompatibility`.
//! - `Evaluate` produces a `Hosted::Diagnostic` audit record with a stable
//!   code, decision word, reason variant and requirement list.
//!
//! ## Limits
//!
//! - Pure evaluator tests only: no filesystem, clock, process or environment
//!   access. The one `Audit::Record` call exercises the diagnostic shape; it
//!   does not assert global registry counters.

#[test]
fn Allow_Requires_Every_Source() {
	let Permissions = vec![String::from("file.read")];

	let Capabilities = [ProfileCapability { Name: "WebSocket", Value: "Mist" }];

	let Commands = ["DebugREPLResult", "dns_resolve"];

	let Granted = ["core:event:allow-emit"];

	let Policy = Policy {
		ManifestPermissions: &Permissions,

		ProfileCapabilities: &Capabilities,

		WorkspaceTrusted: Some(true),

		ManifestUntrustedWorkspace: WorkspaceSupport::Supported,

		UserConsent: UserConsent::Granted,

		SignatureTrust: SignatureTrust::Trusted,

		WebviewContentSecurityPolicy: ContentSecurityPolicy::Present,

		TauriAllowedCommands: &Commands,

		TauriGrantedPermissions: &Granted,
	};

	let Requirements = [
		Requirement::ManifestPermission("file.read"),
		Requirement::ProfileCapability { Name: "WebSocket", Value: "Mist" },
		Requirement::ProfileCapabilityEnabled("WebSocket"),
		Requirement::WorkspaceTrust,
		Requirement::ExtensionWorkspaceTrust,
		Requirement::UserConsent,
		Requirement::TrustedSignature,
		Requirement::WebviewContentSecurityPolicy,
		Requirement::TauriCommand("DebugREPLResult"),
		Requirement::TauriPermission("core:event:allow-emit"),
	];

	let Outcome = Evaluate(&Requirements, &Policy);

	assert_eq!(Outcome.Decision, Decision::Allow);

	assert_eq!(Outcome.Audit.Code, Diagnostic::Code::AuthorizationAllowed);

	assert_eq!(Outcome.Audit.Decision, "allow");

	assert_eq!(Outcome.Audit.Reason, "None");

	assert!(
		Outcome.Audit.Requirements.contains("TauriCommand(DebugREPLResult)")
	);

	assert!(Permits(&Requirements, &Policy));
}

#[test]
fn Deny_Outranks_Prompt_And_Reports_First_Refusal() {
	let Policy = Policy::default();

	let Requirements = [
		Requirement::WorkspaceTrust,
		Requirement::ManifestPermission("missing.permission"),
		Requirement::TauriCommand("NotACommand"),
	];

	let Outcome = Evaluate(&Requirements, &Policy);

	assert_eq!(
		Outcome.Decision,
		Decision::Deny(DenyReason::ManifestPermissionUndeclared {
			Permission: String::from("missing.permission"),
		})
	);

	assert_eq!(Outcome.Audit.Code, Diagnostic::Code::AuthorizationRefused);

	assert_eq!(Outcome.Audit.Decision, "deny");

	assert_eq!(Outcome.Audit.Reason, "ManifestPermissionUndeclared");

	assert!(Outcome.Audit.Detail.contains("missing.permission"));
}

#[test]
fn Prompt_Reports_First_Prompt_When_Nothing_Refuses() {
	let Policy = Policy::default();

	let Requirements = [
		Requirement::WorkspaceTrust,
		Requirement::UserConsent,
		Requirement::WebviewContentSecurityPolicy,
	];

	let Outcome = Evaluate(&Requirements, &Policy);

	assert_eq!(
		Outcome.Decision,
		Decision::Prompt(PromptReason::WorkspaceTrustRequired)
	);

	assert_eq!(Outcome.Audit.Reason, "WorkspaceTrustRequired");

	assert_eq!(Outcome.Audit.Code, Diagnostic::Code::AuthorizationRefused);
}

#[test]
fn Workspace_Trust_Prompts_Until_Trusted() {
	let Unknown = Policy { WorkspaceTrusted: None, ..Default::default() };

	assert_eq!(
		Decide(&[Requirement::WorkspaceTrust], &Unknown),
		Decision::Prompt(PromptReason::WorkspaceTrustRequired)
	);

	let Untrusted =
		Policy { WorkspaceTrusted: Some(false), ..Default::default() };

	assert_eq!(
		Decide(&[Requirement::WorkspaceTrust], &Untrusted),
		Decision::Prompt(PromptReason::WorkspaceTrustRequired)
	);

	let Trusted = Policy { WorkspaceTrusted: Some(true), ..Default::default() };

	assert!(Permits(&[Requirement::WorkspaceTrust], &Trusted));
}

#[test]
fn Extension_Workspace_Trust_Uses_Manifest_Support() {
	let Trusted = Policy {
		WorkspaceTrusted: Some(true),

		ManifestUntrustedWorkspace: WorkspaceSupport::Unsupported,

		..Default::default()
	};

	assert!(Permits(&[Requirement::ExtensionWorkspaceTrust], &Trusted));

	let Supported = Policy {
		WorkspaceTrusted: Some(false),

		ManifestUntrustedWorkspace: WorkspaceSupport::Supported,

		..Default::default()
	};

	assert!(Permits(&[Requirement::ExtensionWorkspaceTrust], &Supported));

	let Limited = Policy {
		WorkspaceTrusted: Some(false),

		ManifestUntrustedWorkspace: WorkspaceSupport::Limited,

		..Default::default()
	};

	assert_eq!(
		Decide(&[Requirement::ExtensionWorkspaceTrust], &Limited),
		Decision::Prompt(PromptReason::WorkspaceTrustRequired)
	);

	let Unsupported = Policy {
		WorkspaceTrusted: Some(false),

		ManifestUntrustedWorkspace: WorkspaceSupport::Unsupported,

		..Default::default()
	};

	assert_eq!(
		Decide(&[Requirement::ExtensionWorkspaceTrust], &Unsupported),
		Decision::Deny(DenyReason::ManifestWorkspaceTrustUnsupported)
	);
}

#[test]
fn User_Consent_Unset_Prompts_And_Denied_Refuses() {
	let Unset = Policy::default();

	assert_eq!(
		Decide(&[Requirement::UserConsent], &Unset),
		Decision::Prompt(PromptReason::UserConsentRequired)
	);

	let Denied =
		Policy { UserConsent: UserConsent::Denied, ..Default::default() };

	assert_eq!(
		Decide(&[Requirement::UserConsent], &Denied),
		Decision::Deny(DenyReason::UserConsentDenied)
	);

	let Granted =
		Policy { UserConsent: UserConsent::Granted, ..Default::default() };

	assert!(Permits(&[Requirement::UserConsent], &Granted));
}

#[test]
fn Signature_Trust_Requires_Trusted_Anchor() {
	for State in [
		SignatureTrust::IntegrityVerified,
		SignatureTrust::Untrusted,
		SignatureTrust::Unsigned,
		SignatureTrust::NotEvaluated,
	] {
		let Policy = Policy { SignatureTrust: State, ..Default::default() };

		let Outcome = Evaluate(&[Requirement::TrustedSignature], &Policy);

		assert_eq!(Outcome.Audit.Reason, "SignatureUntrusted");

		match Outcome.Decision {
			Decision::Deny(DenyReason::SignatureUntrusted { Detail }) => {
				assert!(!Detail.is_empty())
			},

			Other => panic!("expected untrusted signature, got {Other:?}"),
		}
	}

	let Policy = Policy {
		SignatureTrust: SignatureTrust::Trusted,
		..Default::default()
	};

	assert!(Permits(&[Requirement::TrustedSignature], &Policy));
}

#[test]
fn Manifest_Permissions_Project_Capabilities_And_Proposals_Are_Compatibility_Owned()
 {
	let Manifest = Manifest {
		EnabledAPIProposals: vec![String::from("workspaceFolderLocations")],

		Capabilities: Some(json!({
			"permissions": ["file.read", "workspace.write"],
			"untrustedWorkspaces": {"description": "partial", "supported": "limited"},
			"virtualWorkspaces": true
		})),

		..Default::default()
	};

	let Facts = Read_Manifest(&Manifest);

	assert_eq!(
		Facts.Permissions,
		vec![String::from("file.read"), String::from("workspace.write"),]
	);

	assert_eq!(Facts.UntrustedWorkspaces, WorkspaceSupport::Limited);

	assert_eq!(Facts.VirtualWorkspaces, WorkspaceSupport::Supported);

	let Declared =
		crate::ExtensionCompatibility::Proposal::Declared_Proposals::Fn(
			&Manifest,
		);

	assert_eq!(Declared, vec![String::from("workspaceFolderLocations")]);

	assert_eq!(
		crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn(
			&Declared,
			&[String::from("workspaceFolderLocations")],
			&[String::from("workspaceFolderLocations")],
		),
		crate::ExtensionCompatibility::Answer::Compatibility::Enum::Compatible
	);

	assert_eq!(
		crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn(
			&Declared,

			&[],

			&[String::from("workspaceFolderLocations")],
		),

		crate::ExtensionCompatibility::Answer::Compatibility::Enum::Refuse(
			crate::ExtensionCompatibility::Answer::Refusal::Enum::ProposalNotGranted {
				Proposal: String::from("workspaceFolderLocations"),
			}
		)
	);

	let Empty = Read_Manifest(&Manifest::default());

	assert!(Empty.Permissions.is_empty());

	assert_eq!(Empty.UntrustedWorkspaces, WorkspaceSupport::Unsupported);

	assert_eq!(Empty.VirtualWorkspaces, WorkspaceSupport::Unsupported);
}

#[test]
fn Read_Manifest_Projects_Parsed_Manifest_And_Denies_Undeclared_Permission() {
	let Source = json!({
		"capabilities": {
			"permissions": ["file.read"],
			"untrustedWorkspaces": {"supported": "limited"},
			"virtualWorkspaces": false
		},
		"enabledApiProposals": ["workspaceFolderLocations"],
		"name": "sample",
		"publisher": "sample",
		"version": "1.0.0"
	});

	let Parsed = crate::ExtensionManifest::Parse::Fn("sample", &Source);

	let Facts = Read_Manifest(&Parsed);

	assert_eq!(Facts.Permissions, vec![String::from("file.read")]);

	assert_eq!(Facts.UntrustedWorkspaces, WorkspaceSupport::Limited);

	assert_eq!(Facts.VirtualWorkspaces, WorkspaceSupport::Unsupported);

	let Policy = Policy {
		ManifestPermissions: &Facts.Permissions,
		..Default::default()
	};

	assert!(Permits(&[Requirement::ManifestPermission("file.read")], &Policy));

	assert_eq!(
		Decide(&[Requirement::ManifestPermission("workspace.write")], &Policy),
		Decision::Deny(DenyReason::ManifestPermissionUndeclared {
			Permission: String::from("workspace.write"),
		})
	);

	let Declared =
		crate::ExtensionCompatibility::Proposal::Declared_Proposals::Fn(
			&Parsed,
		);

	assert_eq!(Declared, vec![String::from("workspaceFolderLocations")]);

	assert_eq!(
		crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn(
			&Declared,

			&[],

			&[String::from("workspaceFolderLocations")],
		),

		crate::ExtensionCompatibility::Answer::Compatibility::Enum::Refuse(
			crate::ExtensionCompatibility::Answer::Refusal::Enum::ProposalNotGranted {
				Proposal: String::from("workspaceFolderLocations"),
			}
		)
	);

	assert_eq!(
		crate::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn(
			&Declared,

			&[String::from("workspaceFolderLocations")],

			&[String::from("chatParticipantPrivate")],
		),

		crate::ExtensionCompatibility::Answer::Compatibility::Enum::Refuse(
			crate::ExtensionCompatibility::Answer::Refusal::Enum::ProposalNotDeclared {
				Proposal: String::from("chatParticipantPrivate"),
			}
		)
	);
}

#[test]
fn Workspace_Support_Reads_Boolean_And_Object_Shapes() {
	assert_eq!(Workspace_Support(None), WorkspaceSupport::Unsupported);

	assert_eq!(
		Workspace_Support(Some(&json!(true))),
		WorkspaceSupport::Supported
	);

	assert_eq!(
		Workspace_Support(Some(&json!(false))),
		WorkspaceSupport::Unsupported
	);

	assert_eq!(
		Workspace_Support(Some(&json!("limited"))),
		WorkspaceSupport::Limited
	);

	assert_eq!(
		Workspace_Support(Some(&json!({"supported": true}))),
		WorkspaceSupport::Supported
	);

	assert_eq!(
		Workspace_Support(Some(&json!({"supported": "limited"}))),
		WorkspaceSupport::Limited
	);

	assert_eq!(
		Workspace_Support(Some(
			&json!({"supported": false, "description": "no"})
		)),
		WorkspaceSupport::Unsupported
	);

	assert_eq!(
		Workspace_Support(Some(&json!({"description": "missing"}))),
		WorkspaceSupport::Unsupported
	);
}

#[test]
fn Profile_Capability_Exact_And_Enabled() {
	let Capabilities = [
		ProfileCapability { Name: "WebSocket", Value: "Mist" },
		ProfileCapability { Name: "TierIPC", Value: "Disabled" },
	];

	let Policy =
		Policy { ProfileCapabilities: &Capabilities, ..Default::default() };

	assert!(Permits(
		&[Requirement::ProfileCapability { Name: "WebSocket", Value: "Mist" }],
		&Policy
	));

	assert_eq!(
		Decide(
			&[Requirement::ProfileCapability {
				Name: "WebSocket",
				Value: "Disabled"
			}],
			&Policy
		),
		Decision::Deny(DenyReason::ProfileCapabilityUnavailable {
			Capability: String::from("WebSocket"),

			Required: String::from("Disabled"),
		})
	);

	assert!(Permits(
		&[Requirement::ProfileCapabilityEnabled("WebSocket")],
		&Policy
	));

	assert_eq!(
		Decide(&[Requirement::ProfileCapabilityEnabled("TierIPC")], &Policy),
		Decision::Deny(DenyReason::ProfileCapabilityUnavailable {
			Capability: String::from("TierIPC"),

			Required: String::from("enabled"),
		})
	);

	assert_eq!(
		Decide(&[Requirement::ProfileCapabilityEnabled("Unknown")], &Policy),
		Decision::Deny(DenyReason::ProfileCapabilityUnavailable {
			Capability: String::from("Unknown"),

			Required: String::from("enabled"),
		})
	);
}

#[test]
fn Tauri_Command_And_Permission_Use_Sorted_Tables() {
	let Commands = ["DebugREPLResult", "dns_resolve"];

	let Permissions = ["core:event:allow-emit", "core:window:allow-close"];

	let Policy = Policy {
		TauriAllowedCommands: &Commands,

		TauriGrantedPermissions: &Permissions,

		..Default::default()
	};

	assert!(Permits(&[Requirement::TauriCommand("DebugREPLResult")], &Policy));

	assert!(Permits(
		&[Requirement::TauriPermission("core:event:allow-emit")],
		&Policy
	));

	assert_eq!(
		Decide(&[Requirement::TauriCommand("Debugreplresult")], &Policy),
		Decision::Deny(DenyReason::TauriCommandNotAllowed {
			Command: String::from("Debugreplresult"),
		})
	);

	assert_eq!(
		Decide(&[Requirement::TauriCommand("DebugREPLResult ")], &Policy),
		Decision::Deny(DenyReason::TauriCommandNotAllowed {
			Command: String::from("DebugREPLResult "),
		})
	);

	assert_eq!(
		Decide(&[Requirement::TauriCommand("")], &Policy),
		Decision::Deny(DenyReason::TauriCommandNotAllowed {
			Command: String::new(),
		})
	);

	assert_eq!(
		Decide(
			&[Requirement::TauriPermission("core:process:allow-exit")],
			&Policy
		),
		Decision::Deny(DenyReason::TauriPermissionNotGranted {
			Permission: String::from("core:process:allow-exit"),
		})
	);
}

#[test]
fn Webview_Content_Security_Policy_Detects_Token() {
	assert_eq!(
		ContentSecurityPolicy::Detect(
			"<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'\">"
		),
		ContentSecurityPolicy::Present
	);

	assert_eq!(
		ContentSecurityPolicy::Detect("<html><body>no policy</body></html>"),
		ContentSecurityPolicy::Missing
	);

	let Present = Policy {
		WebviewContentSecurityPolicy: ContentSecurityPolicy::Present,

		..Default::default()
	};

	assert!(Permits(&[Requirement::WebviewContentSecurityPolicy], &Present));

	let Missing = Policy::default();

	assert_eq!(
		Decide(&[Requirement::WebviewContentSecurityPolicy], &Missing),
		Decision::Prompt(PromptReason::WebviewContentSecurityPolicyMissing)
	);
}

#[test]
fn Audit_Carries_Decision_Reason_And_Requirements() {
	let Policy =
		Policy { UserConsent: UserConsent::Denied, ..Default::default() };

	let Outcome = Evaluate(&[Requirement::UserConsent], &Policy);

	assert_eq!(Outcome.Audit.Code, Diagnostic::Code::AuthorizationRefused);

	assert_eq!(
		Outcome.Audit.Message,
		"Authorization deny: user consent was denied"
	);

	assert_eq!(Outcome.Audit.Decision, "deny");

	assert_eq!(Outcome.Audit.Reason, "UserConsentDenied");

	assert_eq!(Outcome.Audit.Detail, "user consent was denied");

	assert_eq!(Outcome.Audit.Requirements, "UserConsent");

	assert_eq!(
		Outcome.Audit.Code.Default_Severity(),
		Diagnostic::Severity::Warn
	);

	let Granted =
		Policy { UserConsent: UserConsent::Granted, ..Default::default() };

	let Allowed = Evaluate(&[Requirement::UserConsent], &Granted);

	assert_eq!(Allowed.Audit.Code, Diagnostic::Code::AuthorizationAllowed);

	assert_eq!(Allowed.Audit.Message, "Authorization allowed: UserConsent");

	assert_eq!(Allowed.Audit.Decision, "allow");

	assert_eq!(Allowed.Audit.Reason, "None");

	assert_eq!(
		Allowed.Audit.Code.Default_Severity(),
		Diagnostic::Severity::Info
	);

	let Record = Outcome.Audit.Record();

	assert_eq!(Record.Code, Diagnostic::Code::AuthorizationRefused);

	assert_eq!(Record.Severity, Diagnostic::Severity::Warn);

	assert!(
		Record
			.Fields
			.iter()
			.any(|(Key, Value)| Key == "decision" && Value == "deny")
	);

	assert!(Record.Fields.iter().any(|(Key, Value)| {
		Key == "reason" && Value == "UserConsentDenied"
	}));
}

#[test]
fn Deny_Reason_Detail_And_Code_Are_Stable() {
	let Reasons = [
		DenyReason::ManifestPermissionUndeclared {
			Permission: String::from("x"),
		},
		DenyReason::ProfileCapabilityUnavailable {
			Capability: String::from("x"),

			Required: String::from("y"),
		},
		DenyReason::UserConsentDenied,
		DenyReason::ManifestWorkspaceTrustUnsupported,
		DenyReason::SignatureUntrusted { Detail: String::from("x") },
		DenyReason::TauriCommandNotAllowed { Command: String::from("x") },
		DenyReason::TauriPermissionNotGranted { Permission: String::from("x") },
	];

	for Reason in Reasons {
		assert!(!Reason.As_Str().is_empty());

		assert!(!Reason.Detail().is_empty());
	}

	assert_eq!(
		PromptReason::UserConsentRequired.As_Str(),
		"UserConsentRequired"
	);

	assert!(!PromptReason::UserConsentRequired.Detail().is_empty());

	assert_eq!(Decision::Allow.As_Str(), "allow");

	assert_eq!(
		Decision::Prompt(PromptReason::UserConsentRequired).As_Str(),
		"prompt"
	);

	assert_eq!(Decision::Deny(DenyReason::UserConsentDenied).As_Str(), "deny");

	assert!(Decision::Allow.Is_Allowed());

	assert!(!Decision::Deny(DenyReason::UserConsentDenied).Is_Allowed());
}

use serde_json::json;

use crate::Diagnostic;
use super::*;

/// Contract law rows: closed status family, allowed-decision absence of a
/// refusal, and deterministic evaluation round-trip.
#[test]
fn Emit_Held_Law_Rows_For_Closed_Status_And_Allowed_Decision_Absence() {
	let Permissions: Vec<String> = Vec::new();

	let Capabilities: Vec<ProfileCapability<'_>> = Vec::new();

	let Commands: [&str; 0] = [];

	let Granted: [&str; 0] = [];

	let Policy = Policy {
		ManifestPermissions: &Permissions,

		ProfileCapabilities: &Capabilities,

		WorkspaceTrusted: Some(true),

		ManifestUntrustedWorkspace: WorkspaceSupport::Supported,

		UserConsent: UserConsent::Granted,

		SignatureTrust: SignatureTrust::Trusted,

		WebviewContentSecurityPolicy: ContentSecurityPolicy::Present,

		TauriAllowedCommands: &Commands,

		TauriGrantedPermissions: &Granted,
	};

	let Requirements: [Requirement<'_>; 0] = [];

	let Outcome = Evaluate(&Requirements, &Policy);

	let Replayed = Evaluate(&Requirements, &Policy);

	assert!(Outcome.Decision.Is_Allowed());

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Absence(
		if Outcome.Decision.Is_Allowed() {
			None
		} else {
			Some(Outcome.Decision.clone())
		},
		"an allowed authorization has no refusal decision",
	));

	Rows.push(Carrier::Verify_Round_Trip(
		Outcome,
		Replayed,
		"authorization evaluation is deterministic",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
