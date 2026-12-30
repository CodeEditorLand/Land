//! # LibraryStore::Test::HostTemplate::Bad_State_Binding_And_Digest_Are_Refused: Bad State Binding And Digest Are Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `Bad_State_Binding_And_Digest_Are_Refused` case as authored.

#[test]
fn Fn() {

	let mut Each = Host::Declaration::Template::Defaults().remove(0);

	Each.State = String::from("Enabled");

	Each.Digest = Host::Declaration::Template::Digest_For::Fn(&Each);

	assert!(
		Host::Declaration::Template::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Host::Declaration::Template::Defaults().remove(0);

	Each.Bindings = vec![String::from("Invoke")];

	Each.Digest = Host::Declaration::Template::Digest_For::Fn(&Each);

	assert!(
		Host::Declaration::Template::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Host::Declaration::Template::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(
		Host::Declaration::Template::Validate(Path::new(""), &Each).is_err()
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
