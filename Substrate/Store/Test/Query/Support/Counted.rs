//! # LibraryStore::Test::Query::Support::Counted: Counted fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Counted` fixture.

#[salsa::tracked]
pub fn Fn(Database:&dyn Database::Trait::Trait, Input:Table::Struct) -> usize {
	RUNS.fetch_add(1, Ordering::SeqCst);

	Input.Artefacts(Database).len()
}

use std::sync::atomic::{AtomicUsize, Ordering};
use salsa::Setter;
use LibraryStore::Runtime::Publish::Published::Struct as Published;
use LibraryStore::Inventory::Query::{Artefact, Cfg, Database, Table};
use super::Runs::Const as RUNS;
