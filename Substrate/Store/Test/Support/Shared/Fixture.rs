//! # LibraryStore::Test::Support::Shared::Fixture: scratch directory with a seeded tree
//!
//! ## Contract
//!
//! - `SharedFixture` holds the fixture root; `New`, `Store`, `Tree`, `Dir` and
//!   `File` create and address its scratch store, seeded `tree/` and files.
//! - `Drop` removes the fixture directory tree.
//!
//! ## Limits
//!
//! - Names are scoped by process id, not by uniqueness within one process;
//!   tests must pass distinct names to avoid sharing paths.

#[path = "Fixture/Dir.rs"]
pub mod Dir;

#[path = "Fixture/File.rs"]
pub mod File;

#[path = "Fixture/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "Fixture/New.rs"]
pub mod New;

#[path = "Fixture/Store.rs"]
pub mod Store;

#[path = "Fixture/Tree.rs"]
pub mod Tree;

/// A scratch directory with a seeded `tree/` and a store path, removed when the
/// value drops: the shared shape the fixture-based tests used to repeat.
pub struct SharedFixture {
	/// The fixture's scratch root directory; removed when the value drops.
	pub Root: PathBuf,
}

use std::path::PathBuf;
