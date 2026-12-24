//! # LibraryStore::Test::HostOverride::An_Override_Naming_A_Retired_Provider_Refuses: An Override Naming A Retired Provider Refuses
//!
//! ## Contract
//!
//! - `Fn` pins the `An_Override_Naming_A_Retired_Provider_Refuses` case as authored.

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostOverride::Provider::Fn as Provider;
use crate::Support::Interface::HostOverride::Override_Row::Fn as Override_Row;

#[test]
fn Fn() {
	let mut Retired = Provider();

	Retired.ID = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = Host::Dispersion::Provider::Digest_For::Fn(&Retired);

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Provider = String::from("Tauri-Old");

	Each.Digest = Host::Dispersion::Override::Digest_For::Fn(&Each);

	let Error = Host::Dispersion::Override::Resolve::Fn(
		"Host/Contract",
		"Clipboard",
		&[Each],
		&[Retired],
	)
	.expect_err("a retired provider refuses");

	assert!(Error.contains("Retired"), "the refusal names the state: {Error}");
}
