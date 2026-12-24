//! # LibraryStore::Interface::Host::Dispersion::Provider::Defaults_Decl

use super::*;

/// The Tauri provider derived from the active `HostTemplate`: the template
/// owns the host id and bindings; the provider adds the requires, tokens and
/// owner the current host carries.
pub(super) fn Fn() -> Vec<Type> {
	let Template = crate::Interface::Host::Declaration::Template::Defaults().remove(0);

	let Requires = vec![
		String::from("tauri"),
		String::from("wry"),
		String::from("tauri-plugin-dialog"),
		String::from("tauri-plugin-fs"),
		String::from("tauri-plugin-localhost"),
	];

	let Tokens = vec![
		String::from("__TAURI__"),
		String::from("MountainIPCInvoke"),
		String::from("@tauri-apps/api"),
		String::from("tauri"),
		String::from("wry"),
	];

	vec![crate::Interface::Host::Declaration::Template::Provider_For::Fn(
		&Template,
		"Host/Contract",
		&Requires,
		&Tokens,
		"Mountain",
	)]
}
