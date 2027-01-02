//! # Hosted::ExtensionCompatibility::Engine::Parse::Engine_Range: one parsed engines.vscode range

/// One parsed `engines.vscode` range (the subset VS Code's validator accepts:
/// `*`, `^x.y.z`, `>=x.y.z`, `x.y.z` with `x` wildcards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::ExtensionCompatibility::Engine) struct Struct {
	pub(in crate::ExtensionCompatibility::Engine) Caret: bool,

	pub(in crate::ExtensionCompatibility::Engine) Minimum: bool,

	pub(in crate::ExtensionCompatibility::Engine) Major: u64,

	pub(in crate::ExtensionCompatibility::Engine) MajorEqual: bool,

	pub(in crate::ExtensionCompatibility::Engine) Minor: u64,

	pub(in crate::ExtensionCompatibility::Engine) MinorEqual: bool,

	pub(in crate::ExtensionCompatibility::Engine) Patch: u64,

	pub(in crate::ExtensionCompatibility::Engine) PatchEqual: bool,

	pub(in crate::ExtensionCompatibility::Engine) NotBefore:
		Option<(u16, u8, u8, u8, u8)>,
}
