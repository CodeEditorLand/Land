//! # LibraryStore::Test::Support::Inventory::Provider::Discard: Discard fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Discard` fixture.

use std::path::Path;
use LibraryStore::Inventory::Provider;
use LibraryStore::Lifecycle::Transition;
use crate::Support::Shared::Scratch::Fn as Scratch;
use super::Native::Fn as Native;

/// One active discard provider row, sealed with its digest.
pub fn Fn() -> Provider::Type {
	let mut Each = Native();

	Each.Channel = String::from("telemetry:*");

	Each.Kind = String::from("Discard");

	Each.ID = Provider::Id_Of::Fn("RendererMain", &Each.Channel, "");

	Each.Digest = Provider::Digest_For::Fn(&Each);

	Each
}
