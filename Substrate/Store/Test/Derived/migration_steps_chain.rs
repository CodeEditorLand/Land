//! # LibraryStore::Test::Derived::migration_steps_chain: steps chain, refuse gaps and migrate rows in memory

#[test]
fn Fn() {
	// A downgrade is refused.
	let Problem =
		Migration::Steps::Fn(Kind::DerivedKindEnum::DecisionPolicy, 2, 1)
			.expect_err("downgrade refused");

	assert!(Problem.contains("down"), "problem was: {Problem}");

	// The same version is an empty chain.
	assert!(
		Migration::Steps::Fn(Kind::DerivedKindEnum::DecisionPolicy, 1, 1)
			.expect("same version")
			.is_empty()
	);

	// A version gap with no registered step is refused by name.
	let Problem =
		Migration::Steps::Fn(Kind::DerivedKindEnum::DecisionPolicy, 0, 1)
			.expect_err("gap refused");

	assert!(Problem.contains("no migration step"), "problem was: {Problem}");

	// A malformed stored schema tag is refused by name.
	let Problem = Migration::Version::Fn(
		Kind::DerivedKindEnum::DecisionPolicy,
		"Land.Other/1",
	)
	.expect_err("bad tag refused");

	assert!(Problem.contains("schema"), "problem was: {Problem}");

	// A local step transforms a row in memory.
	fn Add_Reason(Row: &mut Row::DerivedRowType) -> Result<(), String> {
		Row.Values.push(Column::DerivedColumn {
			Name: String::from("Reason"),

			Value: Value::DerivedValueEnum::Text(String::from("migrated")),
		});

		Ok(())
	}

	let Step = Migration::Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		From: 1,

		To: 2,

		Change: "AddReason",

		Apply: Add_Reason,
	};

	let mut Sample = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Key: String::from("Sample"),

		Values: Vec::new(),

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	};

	Migration::Transform::Fn(&mut Sample, &[Step]).expect("transforms");

	assert_eq!(Sample.Values.len(), 1);

	assert_eq!(Sample.Values[0].Name, "Reason");

	// A step for another kind cannot transform the row.
	let Wrong = Migration::Step::MigrationStepType {
		Kind: Kind::DerivedKindEnum::StateAuthority,

		From: 1,

		To: 2,

		Change: "Wrong",

		Apply: Add_Reason,
	};

	let Problem = Migration::Transform::Fn(&mut Sample, &[Wrong])
		.expect_err("wrong kind refused");

	assert!(Problem.contains("cannot transform"), "problem was: {Problem}");

	// A published store records the current schema version and has no pending
	// migration.
	let Store =
		crate::Support::Shared::Scratch::Fn("derived-migration-current");

	let Valid = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::IdentifierVocabulary,

		Key: String::from("commands/Sample"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Vocabulary"),

				Value: Value::DerivedValueEnum::Text(String::from("commands")),
			},
			Column::DerivedColumn {
				Name: String::from("Identifier"),

				Value: Value::DerivedValueEnum::Text(String::from("Sample")),
			},
			Column::DerivedColumn {
				Name: String::from("Member"),

				Value: Value::DerivedValueEnum::Text(String::from("Sample")),
			},
			Column::DerivedColumn {
				Name: String::from("Ordinal"),

				Value: Value::DerivedValueEnum::Unsigned(0),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	};

	Publish::Fn(&Store, &[Valid]).expect("publishes");

	assert_eq!(
		Migration::Stored::Fn(
			&Store,
			Kind::DerivedKindEnum::IdentifierVocabulary
		)
		.expect("stored"),
		Some(Kind::DerivedKindEnum::IdentifierVocabulary.Version())
	);

	assert!(Migration::Pending::Fn(&Store).expect("pending").is_empty());

	assert!(
		!Migration::Apply::Fn(
			&Store,
			Kind::DerivedKindEnum::IdentifierVocabulary
		)
		.expect("no-op")
	);

	assert!(Migration::Run::Fn(&Store).expect("run").is_empty());

	// An absent store has no stored version and nothing pending.
	let Absent =
		crate::Support::Shared::Scratch::Fn("derived-migration-absent");

	assert_eq!(
		Migration::Stored::Fn(
			&Absent,
			Kind::DerivedKindEnum::IdentifierVocabulary
		)
		.expect("absent"),
		None
	);

	assert!(
		Migration::Pending::Fn(&Absent).expect("pending absent").is_empty()
	);

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{Column, Kind, Migration, Publish, Row, Value};
