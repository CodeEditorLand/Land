//! # LibraryStore::Test::Support::Flow::Commitlog::Entry: Entry fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Entry` fixture.

pub fn Fn() -> LibraryStore::Interface::Host::Declaration::Entry::Type {
	LibraryStore::Interface::Host::Declaration::Entry::Type {
		From: "a".to_string(),

		Host: "Tauri".to_string(),

		Mode: "Disk".to_string(),

		To: "b".to_string(),
	}
}

use std::path::PathBuf;

use LibraryStore::Flow::Commitlog;

use crate::Support::Shared::Scratch::Fn as Scratch;
