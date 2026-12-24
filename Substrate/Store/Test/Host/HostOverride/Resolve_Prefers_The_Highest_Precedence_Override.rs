//! # LibraryStore::Test::HostOverride::Resolve_Prefers_The_Highest_Precedence_Override: Resolve Prefers The Highest Precedence Override
//!
//! ## Contract
//!
//! - `Fn` pins the `Resolve_Prefers_The_Highest_Precedence_Override` case as authored.

#[test]
fn Fn() {
	let Providers = vec![Provider()];

	let Low = Override_Row("O/Low", "Clipboard", 1, "");

	let High = Override_Row("O/High", "Clipboard", 10, "Profile=Desktop");

	let (Provider_Id, Expr) = Host::Dispersion::Override::Resolve::Fn(
		"Host/Contract",
		"Clipboard",
		&[Low.clone(), High.clone()],
		&Providers,
	)
	.expect("resolves");

	assert_eq!(Provider_Id, "Tauri");

	assert!(Expr.contains("__TAURI__"));

	let Error = Host::Dispersion::Override::Resolve::Fn(
		"Host/Contract",
		"Clipboard",
		&[Low.clone(), High, High_Clone(&Low)],
		&Providers,
	)
	.expect_err("two at the top precedence refuse");

	assert!(
		Error.contains("overrides at precedence"),
		"the refusal names the ambiguity: {Error}"
	);

	let (Provider_Id, Expr) =
		Host::Dispersion::Override::Resolve::Fn("Host/Contract", "Invoke", &[], &Providers)
			.expect("no override falls back to the provider");

	assert_eq!(Provider_Id, "Tauri");

	assert!(Expr.contains("__LAND_HOST__"));
}

use std::path::Path;
use LibraryStore::Interface::Host;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Interface::HostOverride::Provider::Fn as Provider;
use crate::Support::Interface::HostOverride::Override_Row::Fn as Override_Row;
use crate::Support::Interface::HostOverride::High_Clone::Fn as High_Clone;
