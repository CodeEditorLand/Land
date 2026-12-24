//! # LibraryStore::Test::Emit::cfg_flags_from_checks_cfg_subscriptions_and_enables_only_on_rails: cfg flags from checks cfg subscriptions and enables only on rails
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_from_checks_cfg_subscriptions_and_enables_only_on_rails` case as authored.

#[test]
fn Fn() {
	let Rails = vec![
		Rail_Row("Capability/Alpha", "On"),
		Rail_Row("Capability/Beta", "Off"),
		Rail_Row("Capability/Gamma", "On"),
	];

	let Subscriptions = vec![
		Subscription_Row(
			"cfg:Alpha",
			"Capability/Alpha",
			"Cfg",
			"land_cap_alpha",
		),
		Subscription_Row("cfg:Beta", "Capability/Beta", "Cfg", "land_cap_beta"),
		Subscription_Row(
			"cfg:Missing",
			"Capability/Missing",
			"Cfg",
			"land_cap_missing",
		),
		Subscription_Row(
			"projection:Gamma",
			"Capability/Gamma",
			"Projection",
			"Rails.md",
		),
		Subscription_Row("cfg:Empty", "Capability/Gamma", "Cfg", ""),
		Subscription_Row(
			"cfg:AlphaAgain",
			"Capability/Alpha",
			"Cfg",
			"land_cap_alpha",
		),
	];

	let Text = Emit::Cfg_Flags_From::Fn(&Rails, &Subscriptions);

	assert_eq!(
		Text,
		[
			"cargo:rustc-check-cfg=cfg(land_cap_alpha)",
			"cargo:rustc-check-cfg=cfg(land_cap_beta)",
			"cargo:rustc-check-cfg=cfg(land_cap_missing)",
			"cargo:rustc-cfg=land_cap_alpha",
		]
		.join("\n")
			+ "\n"
	);

	assert!(
		!Text.contains("cargo:rustc-cfg=land_cap_beta"),
		"an Off rail must not enable its flag"
	);

	assert!(
		!Text.contains("cargo:rustc-cfg=land_cap_missing"),
		"a subscription without a rail must not enable its flag"
	);

	assert!(!Text.contains("Rails.md"), "a non-Cfg consumer must be ignored");
}

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
use crate::Support::Build::Emit::Rail_Row::Fn as Rail_Row;
use crate::Support::Build::Emit::Subscription_Row::Fn as Subscription_Row;
