//! # LibraryStore::Test::HostProvider::The_Default_Contract_And_Provider_Validate: The Default Contract And Provider Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_Contract_And_Provider_Validate` case as authored.

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostProvider::Provider::Fn as Provider;

#[test]
fn Fn() {
	let Contract = Host::Declaration::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	assert!(Host::Declaration::Contract::Validate(Path::new(""), &Contract).is_ok());

	let Each = Provider();

	assert!(Host::Dispersion::Provider::Validate(Path::new(""), &Each).is_ok());
}
