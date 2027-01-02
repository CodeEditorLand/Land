//! # LibraryStore::Test::Derived::derived_kind_table_covers_every_kind: generated derived-kind descriptor coverage and negatives

#[test]
fn Fn() {
	let Rows = Kind::Table::Rows;

	let Kinds = Kind::All();

	assert!(
		Kind::Table::Validate(Rows).is_ok(),
		"descriptor rows validate: {:?}",
		Kind::Table::Validate(Rows).err()
	);

	assert!(
		Kind::Table::Covers(&Kinds, Rows).is_ok(),
		"descriptor rows cover every kind in order: {:?}",
		Kind::Table::Covers(&Kinds, Rows).err()
	);

	assert_eq!(Rows.len(), Kinds.len());

	assert_eq!(Schema::All::Fn().len(), Kinds.len());

	assert_eq!(Migration::All::Fn().len(), Kinds.len());

	for Each_Kind in Kind::All() {
		let Declared = Schema::For::Fn(Each_Kind);

		let Descriptor = Rows
			.iter()
			.find(|Each| Each.Kind == Each_Kind)
			.expect("every kind has a generated descriptor");

		assert_eq!(Declared.Version, 2, "{} schema version", Each_Kind.Name());

		assert_eq!(
			Each_Kind.Name(),
			format!("{:?}", Each_Kind),
			"{} name is its variant identifier",
			Each_Kind.Name()
		);

		assert_eq!(
			Descriptor.Table,
			format!("Derived{}", Each_Kind.Name()),
			"{} table name is Derived<variant>",
			Each_Kind.Name()
		);

		assert_eq!(
			Declared.Producer, Descriptor.Producer,
			"{} producer",
			Each_Kind.Name()
		);

		assert_eq!(
			Descriptor.Table,
			Each_Kind.Table().name(),
			"{} table name",
			Each_Kind.Name()
		);

		assert!(!Descriptor.Columns.is_empty(), "{} columns", Each_Kind.Name());

		assert!(!Descriptor.Slots.is_empty(), "{} slots", Each_Kind.Name());

		assert!(
			!Schema::All::Slot_Set(Each_Kind).is_empty(),
			"{} descriptor slots",
			Each_Kind.Name()
		);

		let Steps = Migration::Steps::Fn(Each_Kind, 1, 2)
			.expect("every kind has a 1 -> 2 migration step");

		assert_eq!(Steps.len(), 1, "{} migration step count", Each_Kind.Name());

		assert_eq!(Steps[0].Change, "CanonicalSlots");

		let Row = Row::DerivedRowType {
			Kind: Each_Kind,
			Key: String::from("TagProbe"),
			Values: Vec::new(),
			Provenance: String::from("Test.Derived"),
			Source_Digest: String::new(),
		};

		let Encoded = Codec::Encode(&Row).expect("tag probe encodes");

		assert_eq!(
			Codec::Decode(&Encoded).expect("tag probe decodes").Kind,
			Each_Kind,
			"{} codec tag round-trip",
			Each_Kind.Name()
		);

		assert_eq!(
			Codec::Decode_View(&Encoded).expect("tag probe views").Kind,
			Each_Kind,
			"{} codec view tag round-trip",
			Each_Kind.Name()
		);
	}

	assert!(Rows.iter().all(|Each| Each.Tag != 14), "reserved tag 14 is unused");

	assert!(Rows.iter().any(|Each| Each.Tag == 1), "first tag stays 1");

	assert!(Rows.iter().any(|Each| Each.Tag == 28), "SourceInventory tag stays 28");

	// Negatives: duplicate kind, duplicate name/tag, reserved tag, empty
	// columns/slots, invalid version/migration, missing/extra descriptor rows.
	let mut Bad = Rows.to_vec();
	let First = Bad[0];
	Bad.push(First);
	assert!(Kind::Table::Validate(&Bad).is_err(), "duplicate kind refused");

	let mut Bad = Rows.to_vec();
	Bad[1].Name = Bad[0].Name;
	assert!(Kind::Table::Validate(&Bad).is_err(), "duplicate name refused");

	let mut Bad = Rows.to_vec();
	Bad[1].Tag = Bad[0].Tag;
	assert!(Kind::Table::Validate(&Bad).is_err(), "duplicate tag refused");

	let mut Bad = Rows.to_vec();
	Bad[0].Tag = 14;
	assert!(Kind::Table::Validate(&Bad).is_err(), "reserved tag refused");

	let mut Bad = Rows.to_vec();
	Bad[0].Columns = &[];
	assert!(Kind::Table::Validate(&Bad).is_err(), "empty columns refused");

	let mut Bad = Rows.to_vec();
	Bad[0].Slots = &[];
	assert!(Kind::Table::Validate(&Bad).is_err(), "empty slots refused");

	let mut Bad = Rows.to_vec();
	Bad[0].Version = 0;
	assert!(Kind::Table::Validate(&Bad).is_err(), "zero version refused");

	let mut Bad = Rows.to_vec();
	Bad[0].Migration.From = 2;
	Bad[0].Migration.To = 2;
	assert!(Kind::Table::Validate(&Bad).is_err(), "invalid migration refused");

	let Kinds = Kind::All();

	assert!(
		Kind::Table::Covers(&Kinds[..Kinds.len() - 1], Rows).is_err(),
		"missing kind coverage refused"
	);

	let Short = Rows[..Rows.len() - 1].to_vec();

	assert!(
		Kind::Table::Covers(&Kinds, &Short).is_err(),
		"missing descriptor refused"
	);
}

use LibraryStore::Derived::{Codec, Kind, Migration, Row, Schema};
use redb::TableHandle;
