//! # LibraryStore::Test::HostProvider::A_Tampered_Contract_Digest_Is_Refused: A Tampered Contract Digest Is Refused
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Tampered_Contract_Digest_Is_Refused` case as authored.

#[test]
fn Fn() {

	let mut Contract = Host::Declaration::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Digest = String::from("0000");

	assert!(
		Host::Declaration::Contract::Validate(Path::new(""), &Contract)
			.is_err()
	);

	let mut Contract = Host::Declaration::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Operations.clear();

	assert!(
		Host::Declaration::Contract::Validate(Path::new(""), &Contract)
			.is_err()
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
