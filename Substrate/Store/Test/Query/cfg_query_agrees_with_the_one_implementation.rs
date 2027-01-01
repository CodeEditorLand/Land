//! # LibraryStore::Test::Query::cfg_query_agrees_with_the_one_implementation: cfg query agrees with the one implementation
//!
//! ## Contract
//!
//! - `Fn` pins the `cfg_query_agrees_with_the_one_implementation` case as
//!   authored.

#[test]
fn Fn() {

	let Database = Database::Store::DatabaseStoreRow::default();

	let Input =
		Table::QueryTable::new(&Database, Vec::new(), Vec::new(), Vec::new());

	assert_eq!(
		Cfg::Fn(&Database, Input).as_str(),

		LibraryStore::Build::Emit::Cfg_Flags_From::Fn(&[], &[]).as_str()
	);
}

use std::sync::atomic::{AtomicUsize, Ordering};

use salsa::Setter;

use LibraryStore::{
	Inventory::Query::{Artefact, Cfg, Database, Table},
	Runtime::Publish::Published::PublishPublished as Published,
};
