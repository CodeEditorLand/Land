//! # LibraryStore::Test::Emit::cfg_flags_checks_compiled_capabilities_and_enables_provided_ones: cfg flags checks compiled capabilities and enables provided ones
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_checks_compiled_capabilities_and_enables_provided_ones` case as authored.

#[test]
fn Fn() {
	let Composition = Composition {
		Capabilities:vec![String::from("Alpha")],

		ID:String::from("Test"),

		Roots:vec![String::from("delta_tree")],
	};

	let Capabilities = vec![
		Capability_Row("Alpha", true, "alpha", ""),
		Capability_Row("Beta", true, "beta", ""),
		Capability_Row("Delta", true, "delta", "delta_tree"),
		Capability_Row("Gamma", false, "gamma", ""),
		Capability_Row("Empty", true, "", ""),
	];

	let Text = Emit::Cfg_Flags::Fn(&Composition, &Capabilities);

	assert_eq!(
		Text,
		[
			"cargo:rustc-check-cfg=cfg(land_cap_alpha)",
			"cargo:rustc-check-cfg=cfg(land_cap_beta)",
			"cargo:rustc-check-cfg=cfg(land_cap_delta)",
			"cargo:rustc-cfg=land_cap_alpha",
			"cargo:rustc-cfg=land_cap_delta",
		]
		.join("\n")
			+ "\n"
	);

	assert!(
		!Text.contains("land_cap_gamma"),
		"an uncompiled capability must not be declared"
	);

	assert!(
		!Text.contains("land_cap_\n") && !Text.contains("cfg(land_cap_)"),
		"an empty feature must not be declared"
	);
}

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
use crate::Support::Build::Emit::Capability_Row::Fn as Capability_Row;
