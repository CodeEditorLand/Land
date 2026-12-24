//! # LibraryStore::Test::Support::Inventory::Provider::Native: Native fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Native` fixture.

/// One active native provider row, sealed with its digest.
pub fn Fn() -> Provider::Type {
	let mut Each = Provider::Type {
		Channel:String::from("statusbar:set"),

		Checks:Vec::new(),

		Digest:String::new(),

		Handler:String::new(),

		ID:Provider::Id_Of::Fn("RendererMain", "statusbar:set", ""),

		Kind:String::from("Native"),

		Method:String::new(),

		Mock:String::new(),

		Owner:String::from("Wind"),

		Plane:String::from("RendererMain"),

		State:String::from("Active"),
	};

	Each.Digest = Provider::Digest_For::Fn(&Each);

	Each
}

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
