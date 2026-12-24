//! # LibraryStore::Test::Support::Inventory::Surface::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn() -> Surface::Type {
	Surface::Type {
		Derivation:String::from("test"),

		ID:Surface::Id_Of::Fn(
			"RendererMain",
			"channel-registration",
			"statusbar",
			"",
		),

		Key:String::from("statusbar"),

		Mechanism:String::from("channel-registration"),

		Method:String::new(),

		Owner:String::from("Wind"),

		Plane:String::from("RendererMain"),

		Provider:String::from("Native"),

		Signature:String::new(),

		Source:String::from("vs/workbench/browser/statusbar.ts:12"),

		Status:String::from("Derived"),
	}
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Inventory::Surface;
use crate::Support::Shared::Scratch::Fn as Scratch;
