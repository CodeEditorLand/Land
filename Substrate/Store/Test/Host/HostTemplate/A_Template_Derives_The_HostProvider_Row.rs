//! # LibraryStore::Test::HostTemplate::A_Template_Derives_The_HostProvider_Row: A Template Derives The HostProvider Row
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Template_Derives_The_HostProvider_Row` case as authored.

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	let Tauri = Host::Declaration::Template::Defaults().remove(0);

	let Base = LibraryStore::Interface::Host::Dispersion::Provider::Defaults().remove(0);

	let Derived = Host::Declaration::Template::Provider_For::Fn(
		&Tauri,
		&Base.Contract,
		&Base.Requires,
		&Base.Tokens,
		&Base.Owner,
	);

	assert_eq!(
		Derived, Base,
		"the Tauri template and the Tauri provider row are one authority"
	);
}
