//! # Hosted::Authorization: one typed authorization evaluator
//!
//! ## Contract
//!
//! - `Requirement` names what an action needs from one of the six policy
//!   sources: extension manifest permissions (`ManifestPermission`), profile
//!   capabilities (`ProfileCapability`, `ProfileCapabilityEnabled`), workspace
//!   trust (`WorkspaceTrust`, `ExtensionWorkspaceTrust`), user consent
//!   (`UserConsent`), VSIX signature trust (`TrustedSignature`) and webview
//!   CSP/Tauri capabilities (`WebviewContentSecurityPolicy`, `TauriCommand`,
//!   `TauriPermission`).
//! - `Policy` is the borrowed snapshot of those sources. `Decide` folds the
//!   requirements into `Decision::Allow`, `Decision::Prompt(reason)` or
//!   `Decision::Deny(reason)`: any refusal wins over any prompt, the first
//!   refusal in requirement order is reported, and the first prompt is reported
//!   when no requirement refuses.
//! - `Evaluate` returns the decision plus an `Audit` carrying the stable
//!   `Diagnostic` code (`AuthorizationAllowed` or `AuthorizationRefused`), the
//!   decision word, the reason variant and the evaluated requirements;
//!   `Audit::Record` records and emits that event through
//!   `Hosted::Diagnostic::Log::Event`.
//! - `Permits` is the allocation-free-on-allow boolean form used by hot
//!   enforcement gates (`Is_Allowed_Command`). Every enforcement site MUST
//!   decide through this module instead of re-deriving a permission, trust,
//!   consent, signature or capability rule locally.
//! - `Read_Manifest` projects an `ExtensionManifest::Manifest::Struct` into
//!   declared manifest permissions (`capabilities.permissions` entries) and its
//!   `untrustedWorkspaces`/`virtualWorkspaces` support states. API proposal
//!   declaration/grant decisions are owned solely by
//!   `Hosted::ExtensionCompatibility::Proposal::Declared_Proposals::Fn`,
//!   `Hosted::ExtensionCompatibility::Proposal::Proposal_Allowed::Fn` and
//!   `Hosted::ExtensionCompatibility::Proposal::Evaluate_Proposals::Fn`.
//! - `ContentSecurityPolicy::Detect` owns the case-insensitive
//!   `content-security-policy` token scan used for webview HTML.
//!
//! ## Limits
//!
//! - Pure evaluation: no I/O, clock, process, environment or network access;
//!   callers read workspace trust, consent, signature reports and generated
//!   capability tables and pass them in `Policy`.
//! - `TauriAllowedCommands` and `TauriGrantedPermissions` MUST be strictly
//!   ascending byte-order slices (the generated `TauriSecurity` tables are);
//!   membership is a binary search. Other slices are linear scans.
//! - The evaluator decides one action; it does not prompt, persist consent,
//!   fetch signatures or mutate workspace trust. A `Prompt` is the caller's
//!   signal that user interaction is required before retrying.
//! - Manifest `enabledApiProposals` is enforced by the upstream TypeScript
//!   proposed-API gate (`checkProposedApiEnabled`) and its typed
//!   declared/granted decision is owned by `Hosted::ExtensionCompatibility`;
//!   this module evaluates declared manifest permissions only.

/// One declared profile capability name/value pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileCapability<'a> {
	/// Stable capability name (for example `WebSocket`).
	pub Name: &'a str,

	/// Resolved value for the active profile (for example `Mist` or
	/// `Disabled`).
	pub Value: &'a str,
}

/// Borrowed snapshot of every authorization source for one decision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy<'a> {
	/// Permission names the extension manifest declares.
	pub ManifestPermissions: &'a [String],

	/// Profile capabilities resolved for the active build.
	pub ProfileCapabilities: &'a [ProfileCapability<'a>],

	/// Whether the current workspace is trusted; `None` means unknown.
	pub WorkspaceTrusted: Option<bool>,

	/// Manifest support for running in an untrusted workspace.
	pub ManifestUntrustedWorkspace: WorkspaceSupport,

	/// User consent for the action.
	pub UserConsent: UserConsent,

	/// VSIX signer trust state.
	pub SignatureTrust: SignatureTrust,

	/// Webview HTML Content-Security-Policy state.
	pub WebviewContentSecurityPolicy: ContentSecurityPolicy,

	/// Tauri application command allowlist (strictly ascending).
	pub TauriAllowedCommands: &'a [&'a str],

	/// Tauri plugin permission grants (strictly ascending).
	pub TauriGrantedPermissions: &'a [&'a str],
}

/// What one action requires from the policy sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement<'a> {
	/// The manifest must declare the named permission.
	ManifestPermission(&'a str),

	/// The active profile must resolve `Name` to exactly `Value`.
	ProfileCapability { Name: &'a str, Value: &'a str },

	/// The active profile must resolve `Name` to a value other than
	/// `Disabled`.
	ProfileCapabilityEnabled(&'a str),

	/// The workspace must be trusted; an untrusted or unknown workspace
	/// prompts for trust.
	WorkspaceTrust,

	/// The workspace must be trusted unless the manifest supports untrusted
	/// workspaces; `Limited` prompts, `Unsupported` refuses.
	ExtensionWorkspaceTrust,

	/// The user must have consented; unset consent prompts, denied refuses.
	UserConsent,

	/// The VSIX signer must be a configured trust anchor.
	TrustedSignature,

	/// The webview HTML must declare a Content-Security-Policy; a missing
	/// policy prompts.
	WebviewContentSecurityPolicy,

	/// The Tauri capability must allow the named application command.
	TauriCommand(&'a str),

	/// The Tauri capability must grant the named plugin permission.
	TauriPermission(&'a str),
}

/// User consent state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UserConsent {
	/// The user granted the action.
	Granted,

	/// The user refused the action.
	Denied,

	/// No consent decision exists yet; the action prompts.
	#[default]
	Unset,
}

/// VSIX signature trust state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignatureTrust {
	/// Integrity passed and the signer certificate matched a configured pin.
	Trusted,

	/// Integrity passed but the signer is not a configured trust anchor.
	IntegrityVerified,

	/// The signer certificate is invalid or not trusted.
	Untrusted,

	/// The package carries no verified signature.
	Unsigned,

	/// No signature verification was performed.
	#[default]
	NotEvaluated,
}

/// Webview HTML Content-Security-Policy state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContentSecurityPolicy {
	/// The HTML declares a `content-security-policy` token.
	Present,

	/// The HTML does not declare a `content-security-policy` token.
	#[default]
	Missing,
}

/// Extension manifest workspace-support state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkspaceSupport {
	/// The extension runs fully in the restricted workspace.
	Supported,

	/// The extension runs with reduced features.
	Limited,

	/// The extension must not run in the restricted workspace.
	#[default]
	Unsupported,
}

/// Why an action needs user interaction before it can be allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptReason {
	/// The workspace is untrusted or unknown.
	WorkspaceTrustRequired,

	/// No user consent decision exists.
	UserConsentRequired,

	/// The webview HTML has no Content-Security-Policy.
	WebviewContentSecurityPolicyMissing,
}

impl PromptReason {
	/// Stable reason variant name used in audit fields.
	pub fn As_Str(&self) -> &'static str {
		match self {
			PromptReason::WorkspaceTrustRequired => "WorkspaceTrustRequired",

			PromptReason::UserConsentRequired => "UserConsentRequired",

			PromptReason::WebviewContentSecurityPolicyMissing => {
				"WebviewContentSecurityPolicyMissing"
			},
		}
	}

	/// Human-readable explanation of the prompt.
	pub fn Detail(&self) -> String {
		match self {
			PromptReason::WorkspaceTrustRequired => {
				String::from(
					"workspace trust is required before this action is allowed",
				)
			},

			PromptReason::UserConsentRequired => {
				String::from(
					"user consent is required before this action is allowed",
				)
			},

			PromptReason::WebviewContentSecurityPolicyMissing => {
				String::from(
					"webview HTML does not declare a Content-Security-Policy",
				)
			},
		}
	}
}

/// Why an action is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DenyReason {
	/// The manifest does not declare the permission.
	ManifestPermissionUndeclared { Permission: String },

	/// The active profile does not satisfy the capability requirement.
	ProfileCapabilityUnavailable { Capability: String, Required: String },

	/// The user denied consent.
	UserConsentDenied,

	/// The manifest does not support the untrusted workspace.
	ManifestWorkspaceTrustUnsupported,

	/// The VSIX signer is not a trusted anchor.
	SignatureUntrusted { Detail: String },

	/// The Tauri capability does not allow the application command.
	TauriCommandNotAllowed { Command: String },

	/// The Tauri capability does not grant the plugin permission.
	TauriPermissionNotGranted { Permission: String },
}

impl DenyReason {
	/// Stable reason variant name used in audit fields.
	pub fn As_Str(&self) -> &'static str {
		match self {
			DenyReason::ManifestPermissionUndeclared { .. } => {
				"ManifestPermissionUndeclared"
			},

			DenyReason::ProfileCapabilityUnavailable { .. } => {
				"ProfileCapabilityUnavailable"
			},

			DenyReason::UserConsentDenied => "UserConsentDenied",

			DenyReason::ManifestWorkspaceTrustUnsupported => {
				"ManifestWorkspaceTrustUnsupported"
			},

			DenyReason::SignatureUntrusted { .. } => "SignatureUntrusted",

			DenyReason::TauriCommandNotAllowed { .. } => {
				"TauriCommandNotAllowed"
			},

			DenyReason::TauriPermissionNotGranted { .. } => {
				"TauriPermissionNotGranted"
			},
		}
	}

	/// Human-readable explanation of the refusal.
	pub fn Detail(&self) -> String {
		match self {
			DenyReason::ManifestPermissionUndeclared { Permission } => {
				format!("manifest does not declare permission '{Permission}'")
			},

			DenyReason::ProfileCapabilityUnavailable {
				Capability,

				Required,
			} => {
				format!(
					"profile capability '{Capability}' does not resolve to '{Required}'"
				)
			},

			DenyReason::UserConsentDenied => {
				String::from("user consent was denied")
			},

			DenyReason::ManifestWorkspaceTrustUnsupported => {
				String::from("manifest does not support untrusted workspaces")
			},

			DenyReason::SignatureUntrusted { Detail } => Detail.clone(),

			DenyReason::TauriCommandNotAllowed { Command } => {
				format!(
					"Tauri command '{Command}' is not allowed by the generated capability"
				)
			},

			DenyReason::TauriPermissionNotGranted { Permission } => {
				format!(
					"Tauri permission '{Permission}' is not granted by the generated capability"
				)
			},
		}
	}
}

/// The authorization answer for one action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
	/// Every requirement is satisfied.
	Allow,

	/// No requirement refuses, but user interaction is required.
	Prompt(PromptReason),

	/// At least one requirement refuses.
	Deny(DenyReason),
}

impl Decision {
	/// Whether the action may proceed without user interaction.
	pub fn Is_Allowed(&self) -> bool { matches!(self, Decision::Allow) }

	/// Lowercase decision word used in audit fields.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Decision::Allow => "allow",

			Decision::Prompt(_) => "prompt",

			Decision::Deny(_) => "deny",
		}
	}
}

/// The audit trail of one authorization evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
	/// Stable diagnostic code: allowed or refused.
	pub Code: Diagnostic::Code,

	/// Diagnostic message naming the decision and detail.
	pub Message: String,

	/// Decision word (`allow`, `prompt` or `deny`).
	pub Decision: &'static str,

	/// Reason variant name, or `None` when allowed.
	pub Reason: &'static str,

	/// Human-readable refusal or prompt detail; empty when allowed.
	pub Detail: String,

	/// Comma-joined descriptions of the evaluated requirements.
	pub Requirements: String,
}

// Carrier subject Kind for one authorization audit row.
Carrier::Define_Container_Kind!(AuditKind, "AuthorizationAudit", Audit);

/// Canonical Container row carrying one authorization audit row as its Body.
pub type AuditContainer = Carrier::Container<AuditKind>;

/// Canonical Item-role alias for one authorization audit row Container row.
pub type AuditNotice = Carrier::Notice<AuditKind>;

impl Audit {
	/// Wraps one authorization audit row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> AuditContainer {
		AuditContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl Audit {
	/// Record and emit this audit event through
	/// `Hosted::Diagnostic::Log::Event` (process-global registry plus the
	/// installed sink).
	pub fn Record(&self) -> Diagnostic::Record {
		Diagnostic::Log::Event(
			self.Code,
			&self.Message,
			&[
				("decision", self.Decision),
				("reason", self.Reason),
				("detail", self.Detail.as_str()),
				("requirements", self.Requirements.as_str()),
			],
		)
	}
}

/// One decision together with its audit trail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
	/// The allow/prompt/deny decision.
	pub Decision: Decision,

	/// The audit diagnostic for that decision.
	pub Audit: Audit,
}

// Carrier subject Kind for one authorization outcome row.
Carrier::Define_Container_Kind!(OutcomeKind, "AuthorizationOutcome", Outcome);

/// Canonical Container row carrying one authorization outcome row as its Body.
pub type OutcomeContainer = Carrier::Container<OutcomeKind>;

/// Canonical Item-role alias for one authorization outcome row Container row.
pub type OutcomeNotice = Carrier::Notice<OutcomeKind>;

impl Outcome {
	/// Wraps one authorization outcome row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> OutcomeContainer {
		OutcomeContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// Declared manifest permissions and workspace-support states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManifestFacts {
	/// Sorted unique declared permission names from
	/// `capabilities.permissions`; API proposals are evaluated by
	/// `Hosted::ExtensionCompatibility`.
	pub Permissions: Vec<String>,

	/// `capabilities.untrustedWorkspaces` support state.
	pub UntrustedWorkspaces: WorkspaceSupport,

	/// `capabilities.virtualWorkspaces` support state.
	pub VirtualWorkspaces: WorkspaceSupport,
}

// Carrier subject Kind for one authorization manifest facts row.
Carrier::Define_Container_Kind!(
	ManifestFactsKind,
	"AuthorizationManifestFacts",
	ManifestFacts
);

/// Canonical Container row carrying one authorization manifest facts row as its
/// Body.
pub type ManifestFactsContainer = Carrier::Container<ManifestFactsKind>;

/// Canonical Item-role alias for one authorization manifest facts row Container
/// row.
pub type ManifestFactsNotice = Carrier::Notice<ManifestFactsKind>;

impl ManifestFacts {
	/// Wraps one authorization manifest facts row in one canonical Container
	/// row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> ManifestFactsContainer {
		ManifestFactsContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// Projects a parsed extension manifest into authorization facts.
pub fn Read_Manifest(Manifest: &Manifest) -> ManifestFacts {
	let Capabilities = Manifest.Capabilities.as_ref();

	let mut Permissions: Vec<String> = Vec::new();

	if let Some(Items) = Capabilities
		.and_then(|Each| Each.get("permissions"))
		.and_then(Value::as_array)
	{
		for Each in Items {
			if let Some(Name) = Each.as_str() {
				Permissions.push(Name.to_string());
			}
		}
	}

	Permissions.sort();

	Permissions.dedup();

	ManifestFacts {
		Permissions,

		UntrustedWorkspaces: Workspace_Support(
			Capabilities.and_then(|Each| Each.get("untrustedWorkspaces")),
		),

		VirtualWorkspaces: Workspace_Support(
			Capabilities.and_then(|Each| Each.get("virtualWorkspaces")),
		),
	}
}

/// Reads one `capabilities.untrustedWorkspaces` or `virtualWorkspaces` value.
///
/// `true` and `{ "supported": true }` are `Supported`, `"limited"` and
/// `{ "supported": "limited" }` are `Limited`, and every other shape
/// (including absent) is `Unsupported`.
pub fn Workspace_Support(Source: Option<&Value>) -> WorkspaceSupport {
	match Source {
		Some(Value::Bool(true)) => WorkspaceSupport::Supported,

		Some(Value::Bool(false)) => WorkspaceSupport::Unsupported,

		Some(Value::String(Text)) if Text == "limited" => {
			WorkspaceSupport::Limited
		},

		Some(Value::Object(Map)) => {
			match Map.get("supported") {
				Some(Value::Bool(true)) => WorkspaceSupport::Supported,

				Some(Value::String(Text)) if Text == "limited" => {
					WorkspaceSupport::Limited
				},

				_ => WorkspaceSupport::Unsupported,
			}
		},

		_ => WorkspaceSupport::Unsupported,
	}
}

impl ContentSecurityPolicy {
	/// Scans webview HTML for the case-insensitive `content-security-policy`
	/// token.
	pub fn Detect(HTML: &str) -> Self {
		if HTML.to_ascii_lowercase().contains("content-security-policy") {
			ContentSecurityPolicy::Present
		} else {
			ContentSecurityPolicy::Missing
		}
	}
}

impl Requirement<'_> {
	/// Stable description of one requirement for audit fields.
	pub fn Describe(&self) -> String {
		match self {
			Requirement::ManifestPermission(Permission) => {
				format!("ManifestPermission({Permission})")
			},

			Requirement::ProfileCapability { Name, Value } => {
				format!("ProfileCapability({Name}={Value})")
			},

			Requirement::ProfileCapabilityEnabled(Name) => {
				format!("ProfileCapabilityEnabled({Name})")
			},

			Requirement::WorkspaceTrust => String::from("WorkspaceTrust"),

			Requirement::ExtensionWorkspaceTrust => {
				String::from("ExtensionWorkspaceTrust")
			},

			Requirement::UserConsent => String::from("UserConsent"),

			Requirement::TrustedSignature => String::from("TrustedSignature"),

			Requirement::WebviewContentSecurityPolicy => {
				String::from("WebviewContentSecurityPolicy")
			},

			Requirement::TauriCommand(Command) => {
				format!("TauriCommand({Command})")
			},

			Requirement::TauriPermission(Permission) => {
				format!("TauriPermission({Permission})")
			},
		}
	}
}

/// One requirement verdict before aggregation.
enum Verdict {
	Satisfied,

	Prompted(PromptReason),

	Refused(DenyReason),
}

/// Evaluates one requirement against the policy snapshot.
fn Evaluate_Requirement<'a>(
	Requirement: &Requirement<'a>,

	Policy: &Policy<'a>,
) -> Verdict {
	match Requirement {
		Requirement::ManifestPermission(Permission) => {
			if Policy
				.ManifestPermissions
				.iter()
				.any(|Each| Each.as_str() == *Permission)
			{
				Verdict::Satisfied
			} else {
				Verdict::Refused(DenyReason::ManifestPermissionUndeclared {
					Permission: (*Permission).to_string(),
				})
			}
		},

		Requirement::ProfileCapability { Name, Value } => {
			let Found = Policy
				.ProfileCapabilities
				.iter()
				.find(|Each| Each.Name == *Name);

			match Found {
				Some(Each) if Each.Value == *Value => Verdict::Satisfied,

				_ => {
					Verdict::Refused(DenyReason::ProfileCapabilityUnavailable {
						Capability: (*Name).to_string(),

						Required: (*Value).to_string(),
					})
				},
			}
		},

		Requirement::ProfileCapabilityEnabled(Name) => {
			let Found = Policy
				.ProfileCapabilities
				.iter()
				.find(|Each| Each.Name == *Name);

			match Found {
				Some(Each) if Each.Value != "Disabled" => Verdict::Satisfied,

				_ => {
					Verdict::Refused(DenyReason::ProfileCapabilityUnavailable {
						Capability: (*Name).to_string(),

						Required: String::from("enabled"),
					})
				},
			}
		},

		Requirement::WorkspaceTrust => {
			match Policy.WorkspaceTrusted {
				Some(true) => Verdict::Satisfied,

				_ => Verdict::Prompted(PromptReason::WorkspaceTrustRequired),
			}
		},

		Requirement::ExtensionWorkspaceTrust => {
			match Policy.WorkspaceTrusted {
				Some(true) => Verdict::Satisfied,

				_ => {
					match Policy.ManifestUntrustedWorkspace {
						WorkspaceSupport::Supported => Verdict::Satisfied,

						WorkspaceSupport::Limited => {
							Verdict::Prompted(
								PromptReason::WorkspaceTrustRequired,
							)
						},

						WorkspaceSupport::Unsupported => {
							Verdict::Refused(
								DenyReason::ManifestWorkspaceTrustUnsupported,
							)
						},
					}
				},
			}
		},

		Requirement::UserConsent => {
			match Policy.UserConsent {
				UserConsent::Granted => Verdict::Satisfied,

				UserConsent::Denied => {
					Verdict::Refused(DenyReason::UserConsentDenied)
				},

				UserConsent::Unset => {
					Verdict::Prompted(PromptReason::UserConsentRequired)
				},
			}
		},

		Requirement::TrustedSignature => {
			match Policy.SignatureTrust {
				SignatureTrust::Trusted => Verdict::Satisfied,

				SignatureTrust::IntegrityVerified => {
					Verdict::Refused(DenyReason::SignatureUntrusted {
						Detail: String::from(
							"signature integrity verified, signer is not a configured trust anchor",
						),
					})
				},

				SignatureTrust::Untrusted => {
					Verdict::Refused(DenyReason::SignatureUntrusted {
						Detail: String::from(
							"signer certificate is not trusted",
						),
					})
				},

				SignatureTrust::Unsigned => {
					Verdict::Refused(DenyReason::SignatureUntrusted {
						Detail: String::from("VSIX package is unsigned"),
					})
				},

				SignatureTrust::NotEvaluated => {
					Verdict::Refused(DenyReason::SignatureUntrusted {
						Detail: String::from("signature was not verified"),
					})
				},
			}
		},

		Requirement::WebviewContentSecurityPolicy => {
			match Policy.WebviewContentSecurityPolicy {
				ContentSecurityPolicy::Present => Verdict::Satisfied,

				ContentSecurityPolicy::Missing => {
					Verdict::Prompted(
						PromptReason::WebviewContentSecurityPolicyMissing,
					)
				},
			}
		},

		Requirement::TauriCommand(Command) => {
			if Policy.TauriAllowedCommands.binary_search(Command).is_ok() {
				Verdict::Satisfied
			} else {
				Verdict::Refused(DenyReason::TauriCommandNotAllowed {
					Command: (*Command).to_string(),
				})
			}
		},

		Requirement::TauriPermission(Permission) => {
			if Policy.TauriGrantedPermissions.binary_search(Permission).is_ok()
			{
				Verdict::Satisfied
			} else {
				Verdict::Refused(DenyReason::TauriPermissionNotGranted {
					Permission: (*Permission).to_string(),
				})
			}
		},
	}
}

/// Folds every requirement into one decision: refusal wins over prompt, the
/// first refusal in requirement order is reported, and the first prompt is
/// reported when nothing refuses.
pub fn Decide<'a>(
	Requirements: &[Requirement<'a>],

	Policy: &Policy<'a>,
) -> Decision {
	let mut Prompt: Option<PromptReason> = None;

	for Each in Requirements {
		match Evaluate_Requirement(Each, Policy) {
			Verdict::Satisfied => {},

			Verdict::Prompted(Reason) => {
				if Prompt.is_none() {
					Prompt = Some(Reason);
				}
			},

			Verdict::Refused(Reason) => return Decision::Deny(Reason),
		}
	}

	match Prompt {
		Some(Reason) => Decision::Prompt(Reason),

		None => Decision::Allow,
	}
}

/// Whether every requirement is satisfied without building an audit record.
pub fn Permits<'a>(
	Requirements: &[Requirement<'a>],

	Policy: &Policy<'a>,
) -> bool {
	matches!(Decide(Requirements, Policy), Decision::Allow)
}

/// Evaluates every requirement and returns the decision with its audit trail.
pub fn Evaluate<'a>(
	Requirements: &[Requirement<'a>],

	Policy: &Policy<'a>,
) -> Outcome {
	let Decision = Decide(Requirements, Policy);

	let Decision_Text = Decision.As_Str();

	let (Reason_Code, Detail) = match &Decision {
		Decision::Allow => ("None", String::new()),

		Decision::Prompt(Reason) => (Reason.As_Str(), Reason.Detail()),

		Decision::Deny(Reason) => (Reason.As_Str(), Reason.Detail()),
	};

	let Requirements_Text = Requirements
		.iter()
		.map(|Each| Each.Describe())
		.collect::<Vec<_>>()
		.join(", ");

	let Message = if Decision.Is_Allowed() {
		format!("Authorization allowed: {Requirements_Text}")
	} else {
		format!("Authorization {Decision_Text}: {Detail}")
	};

	let Code = if Decision.Is_Allowed() {
		Diagnostic::Code::AuthorizationAllowed
	} else {
		Diagnostic::Code::AuthorizationRefused
	};

	Outcome {
		Decision,

		Audit: Audit {
			Code,

			Message,

			Decision: Decision_Text,

			Reason: Reason_Code,

			Detail,

			Requirements: Requirements_Text,
		},
	}
}

#[cfg(test)]
#[path = "Authorization/Test.rs"]
mod Test;

use serde_json::Value;

use crate::{Diagnostic, ExtensionManifest::Manifest::Struct as Manifest};
