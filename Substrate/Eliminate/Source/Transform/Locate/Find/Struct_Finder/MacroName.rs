//! # Eliminate::Transform::Locate::Find::Struct_Finder::MacroName: a macro's last path segment

/// The last path segment of a macro's invocation path, e.g. `json` for
/// `serde_json::json!`.
pub(super) fn Fn(Mac: &syn::Macro) -> Option<String> {
	Mac.path.segments.last().map(|Each| Each.ident.to_string())
}
