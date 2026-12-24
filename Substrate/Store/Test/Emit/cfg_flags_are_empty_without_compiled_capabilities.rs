//! # LibraryStore::Test::Emit::cfg_flags_are_empty_without_compiled_capabilities: cfg flags are empty without compiled capabilities
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_are_empty_without_compiled_capabilities` case as authored.

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
use crate::Support::Build::Emit::Capability_Row::Fn as Capability_Row;

#[test]
fn Fn() {
	let Composition = Composition {
		Capabilities:Vec::new(),

		ID:String::from("Empty"),

		Roots:Vec::new(),
	};

	let Capabilities = vec![Capability_Row("Gamma", false, "gamma", "")];

	assert_eq!(Emit::Cfg_Flags::Fn(&Composition, &Capabilities), "");

	assert_eq!(Emit::Cfg_Flags::Fn(&Composition, &[]), "");
}
