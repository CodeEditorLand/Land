//! # LibraryStore::Test::Emit::cfg_flags_are_empty_without_compiled_capabilities: cfg flags are empty without compiled capabilities
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_are_empty_without_compiled_capabilities` case as
//!   authored.

#[test]
fn Fn() {
	let Composition = Composition {
		Capabilities: Vec::new(),

		ID: String::from("Empty"),

		Roots: Vec::new(),
	};

	assert_eq!(
		Emit::Cfg_Flags::Fn(
			&Composition,
			&vec![Capability_Row("Gamma", false, "gamma", "")]
		),
		""
	);

	assert_eq!(Emit::Cfg_Flags::Fn(&Composition, &[]), "");
}

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};

use crate::Support::Build::Emit::Capability_Row::Fn as Capability_Row;
