//! # Hosted::ExtensionCompatibility::Resolver::Request: the typed request for one extension compatibility decision

/// The typed request for one extension compatibility decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Product version to compare against `engines.vscode`.
	pub Product_Version: String,

	/// Product build date for `-YYYYMMDD[HH[MM]]` engine suffixes.
	pub Product_Date: Option<String>,

	/// Host target platform in VS Code spelling (`win32-x64`, ...).
	pub Host_Platform: String,

	/// Extension's own target platform, when the manifest/VSIX names one.
	pub Extension_Platform: Option<String>,

	/// API proposals the product grants this extension.
	pub Granted_Proposals: Vec<String>,

	/// API proposals the extension actually uses and must be allowed.
	pub Requested_Proposals: Vec<String>,

	/// Installed extension identifiers.
	pub Installed_Extensions: Vec<String>,

	/// Whether the extension is a built-in (built-ins skip engine checks).
	pub Builtin: bool,

	/// Whether to evaluate the engine even for built-in/declarative manifests.
	pub Require_Engine: bool,

	/// Whether to evaluate required extension dependencies.
	pub Check_Dependencies: bool,
}

pub mod Default;
