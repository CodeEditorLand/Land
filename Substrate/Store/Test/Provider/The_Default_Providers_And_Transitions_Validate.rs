//! # LibraryStore::Test::Provider::The_Default_Providers_And_Transitions_Validate: The Default Providers And Transitions Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_Providers_And_Transitions_Validate` case as authored.

#[test]
fn Fn() {
	let Providers = Provider::Defaults();

	assert!(
		Providers.is_empty(),
		"provider defaults are derived by Maintain::Derive::Provider from \
		 Common::Route::Swallow"
	);

	for Each in &Providers {
		assert!(
			Provider::Validate(Path::new(""), Each).is_ok(),
			"provider `{}` validates",
			Each.ID
		);
	}

	let Transition = Transition::Defaults();

	assert!(!Transition.is_empty());

	for Each in &Transition {
		assert!(
			Transition::Validate(Path::new(""), Each).is_ok(),
			"transition `{}` validates",
			Each.ID
		);
	}
}

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
