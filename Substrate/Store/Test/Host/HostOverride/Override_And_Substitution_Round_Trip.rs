//! # LibraryStore::Test::HostOverride::Override_And_Substitution_Round_Trip: Override And Substitution Round Trip
//!
//! ## Contract
//!
//! - `Fn` pins the `Override_And_Substitution_Round_Trip` case as authored.

#[test]
fn Fn() {
	let At = Scratch("host-override");

	Host::Dispersion::Provider::Write(&At, &Host::Dispersion::Provider::Defaults())
		.expect("writes providers");

	Host::Dispersion::Override::Write(&At, &[Override_Row("O", "Clipboard", 1, "")])
		.expect("writes overrides");

	Host::Dispersion::Substitution::Write(
		&At,
		&[Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active")],
	)
	.expect("writes substitutions");

	assert_eq!(Host::Dispersion::Override::Read(&At).expect("reads overrides").len(), 1);

	assert_eq!(
		Host::Dispersion::Substitution::Read(&At).expect("reads substitutions").len(),
		1
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostOverride::Provider::Fn as Provider;
use crate::Support::Interface::HostOverride::Override_Row::Fn as Override_Row;
use crate::Support::Interface::HostOverride::Sub_Row::Fn as Sub_Row;
