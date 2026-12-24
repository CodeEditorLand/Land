//! # LibraryStore::Test::Query::a_second_question_over_the_same_capture_does_not_run_again: a second question over the same capture does not run again
//!
//! ## Contract
//!
//! - `Fn` pins the `a_second_question_over_the_same_capture_does_not_run_again` case as authored.

#[test]
fn Fn() {
	RUNS.store(0, Ordering::SeqCst);

	let mut Database = Database::Store::Struct::default();

	let Input = Table::Struct::new(
		&Database,
		Vec::new(),
		Vec::new(),
		vec![Row("Rest", "Tree", "aaaa")],
	);

	assert_eq!(*Counted(&Database, Input), 1);

	assert_eq!(RUNS.load(Ordering::SeqCst), 1);

	assert_eq!(*Counted(&Database, Input), 1);

	assert_eq!(
		RUNS.load(Ordering::SeqCst),
		1,
		"a memoised query must not run again"
	);

	// A changed capture is a new input, so the query runs again.
	Input
		.set_Artefacts(&mut Database)
		.to(vec![Row("Rest", "Tree", "aaaa"), Row("Sky", "Pages", "bbbb")]);

	assert_eq!(*Counted(&Database, Input), 2);

	assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}

use std::sync::atomic::{AtomicUsize, Ordering};
use salsa::Setter;
use LibraryStore::Runtime::Publish::Published::Struct as Published;
use LibraryStore::Inventory::Query::{Artefact, Cfg, Database, Table};
use crate::Support::Runs::Const as RUNS;
use crate::Support::Counted::Fn as Counted;
use crate::Support::Row::Fn as Row;
