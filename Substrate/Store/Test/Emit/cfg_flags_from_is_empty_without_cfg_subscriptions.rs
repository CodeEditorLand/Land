//! # LibraryStore::Test::Emit::cfg_flags_from_is_empty_without_cfg_subscriptions: cfg flags from is empty without cfg subscriptions
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_flags_from_is_empty_without_cfg_subscriptions` case as authored.

use LibraryStore::Contract::Capability::Type as Capability;
use LibraryStore::Contract::Composition::Type as Composition;
use LibraryStore::Build::Emit;
use LibraryStore::Flow::Rail::Type as Rail;
use LibraryStore::Projection::Subscription::Type as Subscription;
use crate::Support::Build::Emit::Rail_Row::Fn as Rail_Row;
use crate::Support::Build::Emit::Subscription_Row::Fn as Subscription_Row;

#[test]
fn Fn() {
	let Rails = vec![Rail_Row("Capability/Alpha", "On")];

	let Subscriptions = vec![
		Subscription_Row(
			"projection:Rails",
			"Capability/Alpha",
			"Projection",
			"Rails.md",
		),
		Subscription_Row("cfg:Empty", "Capability/Alpha", "Cfg", ""),
	];

	assert_eq!(Emit::Cfg_Flags_From::Fn(&Rails, &Subscriptions), "");

	assert_eq!(Emit::Cfg_Flags_From::Fn(&[], &[]), "");
}
