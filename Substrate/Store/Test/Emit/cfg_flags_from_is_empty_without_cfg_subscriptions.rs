//! # LibraryStore::Test::Emit::cfg_flags_from_is_empty_without_cfg_subscriptions: cfg flags from is empty without cfg subscriptions
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_from_is_empty_without_cfg_subscriptions` case as
//!   authored.

#[test]
fn Fn() {

	assert_eq!(
		Emit::Cfg_Flags_From::Fn(
			&vec![Rail_Row("Capability/Alpha", "On")],

			&vec![
				Subscription_Row(
					"projection:Rails",

					"Capability/Alpha",

					"Projection",

					"Rails.md",
				),

				Subscription_Row("cfg:Empty", "Capability/Alpha", "Cfg", ""),
			]
		),

		""
	);

	assert_eq!(Emit::Cfg_Flags_From::Fn(&[], &[]), "");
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

use crate::Support::Build::Emit::{
	Rail_Row::Fn as Rail_Row,
	Subscription_Row::Fn as Subscription_Row,
};
