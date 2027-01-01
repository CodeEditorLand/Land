//! # LibraryStore::Test::Support::Foundation::Event::Probe: Probe fixture
//!
//! ## Contract
//!
//! - `Const` provides the `Probe` fixture.

pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Event_Probe");

use std::path::PathBuf;

use redb::TableDefinition;

use LibraryStore::Foundation::Family;

use crate::Support::Shared::Scratch::Fn as Scratch;
