//! # LibraryStore::Test::HostProvider::A_Provider_Refuses_Bad_Bindings_State_And_Digest: A Provider Refuses Bad Bindings State And Digest
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Provider_Refuses_Bad_Bindings_State_And_Digest` case as
//!   authored.

#[test]
fn Fn() {

	let mut Each = Provider();

	Each.Bindings.push(String::from("Invoke=again"));

	assert!(
		Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Provider();

	Each.Bindings = vec![String::from("no-equals")];

	assert!(
		Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Provider();

	Each.State = String::from("Gone");

	assert!(
		Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Provider();

	Each.Digest = String::from("0000");

	assert!(
		Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_err()
	);

	let mut Each = Provider();

	Each.Contract = String::from("Host/Unknown");

	Each.Digest = Host::Dispersion::Provider::Digest_For::Fn(&Each);

	assert!(
		Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_err()
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostProvider::Provider::Fn as Provider,
	Shared::Scratch::Fn as Scratch,
};
