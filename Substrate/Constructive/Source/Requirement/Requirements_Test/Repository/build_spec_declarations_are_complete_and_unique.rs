//! # Constructive::Requirement::Requirements_Test::build_spec_declarations_are_complete_and_unique: build spec declarations are non-empty, complete and unique

#[test]
fn Fn() {
	let mut Seen = BBTreeSet::new();

	for Each in Spec {
		for (Field, Value) in [
			("ID", Each.ID),
			("Subject", Each.Subject),
			("Predicate", Each.Predicate),
			("Expected", Each.Expected),
			("Gate", Each.Gate),
		] {
			assert!(
				!Value.trim().is_empty(),
				"build spec `{}` has an empty {Field}",
				Each.ID
			);
		}

		assert!(
			Seen.insert(Each.ID),
			"build spec `{}` is declared twice",
			Each.ID
		);
	}

	assert!(!Spec.is_empty(), "the build spec declaration is empty");

	assert_eq!(
		Records().len(),
		Spec.len(),
		"every declared spec with a subject and a gate is projected"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
