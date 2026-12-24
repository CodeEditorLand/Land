//! # LibraryStore::Test::Query::cfg_query_agrees_with_the_one_implementation: cfg query agrees with the one implementation
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_query_agrees_with_the_one_implementation` case as authored.

#[test]
fn Fn() {
	let Database = Database::Store::Struct::default();

	let Input =
		Table::Struct::new(&Database, Vec::new(), Vec::new(), Vec::new());

	assert_eq!(
		Cfg::Fn(&Database, Input).as_str(),
		LibraryStore::Build::Emit::Cfg_Flags_From::Fn(&[], &[]).as_str()
	);
}

use std::sync::atomic::{AtomicUsize, Ordering};
use salsa::Setter;
use LibraryStore::Runtime::Publish::Published::Struct as Published;
use LibraryStore::Inventory::Query::{Artefact, Cfg, Database, Table};
