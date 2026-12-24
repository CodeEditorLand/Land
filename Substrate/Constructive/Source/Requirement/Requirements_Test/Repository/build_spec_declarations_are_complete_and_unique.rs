//! # Constructive::Requirement::Requirements_Test::build_spec_declarations_are_complete_and_unique

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let mut Seen = std::collections::BTreeSet::new();

	for Each in Spec {
		for (Field, Value) in [
			("Id", Each.ID),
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
