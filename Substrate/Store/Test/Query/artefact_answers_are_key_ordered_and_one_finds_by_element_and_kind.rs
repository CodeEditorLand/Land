//! # LibraryStore::Test::Query::artefact_answers_are_key_ordered_and_one_finds_by_element_and_kind: artefact answers are key ordered and one finds by element and kind
//!
//! ## Contract
//!
//! - `Fn` pins the
//!   `artefact_answers_are_key_ordered_and_one_finds_by_element_and_kind` case
//!   as authored.

#[test]
fn Fn() {

	let Database = Database::Store::DatabaseStoreRow::default();

	let Input = Table::QueryTable::new(
		&Database,

		Vec::new(),

		Vec::new(),

		vec![Row("Sky", "Pages", "bbbb"), Row("Rest", "Tree", "aaaa")],
	);

	let All = Artefact::All::Fn(&Database, Input);

	assert_eq!(All[0].Element, "Rest");

	assert_eq!(All[1].Element, "Sky");

	let One = Artefact::One::Fn(
		&Database,

		Input,

		"Rest".to_string(),

		"Tree".to_string(),
	);

	assert_eq!(One.as_ref().map(|Each| Each.Digest.as_str()), Some("aaaa"));

	assert!(
		Artefact::One::Fn(
			&Database,

			Input,

			"Rest".to_string(),

			"Pages".to_string()
		)
		.is_none()
	);
}

use std::sync::atomic::{AtomicUsize, Ordering};

use salsa::Setter;

use LibraryStore::{
	Inventory::Query::{Artefact, Cfg, Database, Table},
	Runtime::Publish::Published::PublishPublished as Published,
};

use crate::Support::Row::Fn as Row;
