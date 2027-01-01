//! # LibraryStore::Test::Derived::alembic_register_round_trip: Seed_Register survives derived rows
//!
//! ## Contract
//!
//! - `Derived::Alembic::Rows(Seed_Register(), "")` projects one AlembicFlow row
//!   per seed flow plus the one AlembicBenchmarkReport row; every row satisfies
//!   the declared derived schema.
//! - Publish then Read reconstructs a register equal to `Seed_Register()` and a
//!   benchmark report equal to `Seed_Register().To_Benchmark_Report()`; the
//!   read register validates and its Alembic laws A1-A8 hold.
//! - The reuse-relation encoding is lossless for arbitrary label text
//!   (delimiters, separators, non-ASCII) and round-trips every typed field
//!   (Relation, Role, Cardinality, Required).
//! - Negative controls: an unknown transformation label and a row/key mismatch
//!   are refused.

#[test]
fn Fn() {
	let Store = crate::Support::Shared::Scratch::Fn("derived-alembic-register");

	let Seed = Carrier::Seed_Register();

	assert!(!Seed.Is_Empty());

	assert!(Seed.Validate().is_ok());

	let Rows = Alembic::Rows(&Seed, "");

	assert_eq!(Rows.len(), Seed.Len() + 1);

	for Row in &Rows {
		LibraryStore::Derived::Schema::Validate::Fn(Row)
			.expect("declared alembic schema");
	}

	let Published =
		Alembic::Publish(&Store, &Seed).expect("publishes alembic rows");

	assert_eq!(Published, Rows.len());

	let Read = Alembic::Read(&Store).expect("reads alembic register");

	assert_eq!(Read, Seed);

	assert!(Read.Validate().is_ok());

	assert!(Read.Evaluate_Laws().is_empty());

	let Report = Alembic::Read_Report(&Store).expect("reads benchmark report");

	assert_eq!(Report, Seed.To_Benchmark_Report());

	assert!(Report.Validate().is_ok());

	let Link = Carrier::Ontology::Relations::TypeRelationRow::Struct {
		Source: String::from("source:a"),

		Target: String::from("target|b"),

		Relation: Carrier::RelationKind::Enum::Generates,

		Label: String::from("label:with|delimiters\u{1f}and more"),

		Role: Carrier::Ontology::TypeRole::Enum::Observer,

		Cardinality: 7,

		Required: true,
	};

	let Encoded = Alembic::Encode_Relation(&Link);

	assert_eq!(
		Alembic::Decode_Relation(&Encoded).expect("decodes relation"),
		Link
	);

	assert!(Alembic::Decode_Relation("bad").is_err());

	assert!(Alembic::Decode_Relation(&format!("{Encoded}trailing")).is_err());

	let Flow = Seed.Flows()[0];

	let Good = Alembic::Flow_Row(Flow, "");

	assert_eq!(Alembic::Flow_From_Row(&Good).expect("decodes flow"), *Flow);

	let mut Unknown_Transformation = Good.clone();

	for Column in &mut Unknown_Transformation.Values {
		if Column.Name == "Transformation" {
			Column.Value = LibraryStore::Derived::Value::DerivedValueEnum::Text(
				String::from("NotATransformation"),
			);
		}
	}

	assert!(Alembic::Flow_From_Row(&Unknown_Transformation).is_err());

	let mut Wrong_Key = Good.clone();

	Wrong_Key.Key = String::from("Flow:Other");

	assert!(Alembic::Flow_From_Row(&Wrong_Key).is_err());

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::Alembic;
