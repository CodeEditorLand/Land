//! # LibraryStore::Test::Commitlog::incremental_publish_equals_full_publish: diff writes equal a full publish
//!
//! ## Contract
//!
//! - A family table written through a sequence of incremental writes (present,
//!   identical rewrite, added row, changed row, removed row, replaced set,
//!   empty set) ends with the same decoded rows, canonical table digest, stored
//!   projection digest and projection metadata bytes as a fresh store written
//!   once with the final row set.
//! - Every committed write still appends one commitlog row whose logical write
//!   set lists the full incoming key set and the stale keys the write removed.
//! - A `Derived::Publish` sequence (present, identical, add/change, remove)
//!   ends with the same decoded rows, metadata bytes and digest metadata as a
//!   fresh store published once with the final row set, and repeating the final
//!   publish is idempotent.

#[test]
fn Fn() {

	// The streaming family digest keeps the historical canonical material:
	// sorted by key, key, NUL, encoded bytes and newline per row.
	let Encoded =
		vec![(String::from("b"), vec![2u8]), (String::from("a"), vec![1u8])];

	assert_eq!(
		Hosted::Digest::Rows::Fn(&Encoded),

		Hosted::Digest::Bytes::Fn(b"a\0\x01\nb\0\x02\n")
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Row_Diff::Plan::New(&Encoded)
			.Digest()
			.to_string(),

		Hosted::Digest::Rows::Fn(&Encoded),

		"the row-diff plan digest is the canonical Hosted row digest"
	);

	let mut Builder = Hosted::Digest::Rows::Builder::New();

	Builder.Row("a", &[1u8]);

	Builder.Row("b", &[2u8]);

	assert_eq!(
		Builder.Finish(),

		Hosted::Digest::Rows::Fn(&Encoded),

		"the streaming builder equals the sorted digest"
	);

	let Partial = Scratch("incremental-partial");

	let Full = Scratch("incremental-full");

	let Row = |From:&str, To:&str| {
		LibraryStore::Interface::Host::Declaration::Entry::Type {
			From:From.to_string(),

			Host:String::from("Tauri"),

			Mode:String::from("Disk"),

			To:To.to_string(),
		}
	};

	let A = Row("a", "a");

	let B = Row("b", "b");

	let C = Row("c", "c");

	let D = Row("d", "d");

	let Mutated_B = Row("b", "b-changed");

	let Write = |At:&std::path::Path,

	             Rows:&[LibraryStore::Interface::Host::Declaration::Entry::Type]| {
		LibraryStore::Interface::Host::Declaration::Entry::Write(At, Rows)
			.expect("write host entries")
	};

	let Read = |At:&std::path::Path| {
		LibraryStore::Interface::Host::Declaration::Entry::Read(At)
			.expect("read host entries")
	};

	let Digest = |At:&std::path::Path| {
		LibraryStore::Foundation::Family::Table_Digest::Fn(At, "Host_Entry")
			.expect("digest host entries")
	};

	let Stored = |At:&std::path::Path| {
		LibraryStore::Foundation::Family::Stored_Digest::Fn(At, "host_entries")
			.expect("stored digest")
	};

	let Metadata = |At:&std::path::Path| {
		LibraryStore::Foundation::Family::Read_Metadata::Fn(
			At,

			&Tabular::Storage::Table::Metadata_For::Fn("host_entries"),
		)
		.expect("read projection metadata")
	};

	// Incremental sequence: present, identical, add, change, remove, replace,
	// identical final rewrite.
	assert_eq!(Write(&Partial, &[A.clone(), B.clone()]), 2);

	assert_eq!(Write(&Partial, &[A.clone(), B.clone()]), 0);

	assert_eq!(Write(&Partial, &[A.clone(), B.clone(), C.clone()]), 1);

	assert_eq!(
		Write(&Partial, &[A.clone(), Mutated_B.clone(), C.clone()]),

		1,

		"only the changed row is inserted"
	);

	assert_eq!(Write(&Partial, &[A.clone(), C.clone()]), 0);

	assert_eq!(Write(&Partial, &[A.clone(), C.clone()]), 0);

	assert_eq!(Write(&Partial, &[D.clone()]), 1);

	assert_eq!(Write(&Partial, &[D.clone()]), 0);

	// Full publish: one write of the final row set into a fresh store.
	assert_eq!(Write(&Full, &[D.clone()]), 1);

	assert_eq!(Read(&Partial), Read(&Full));

	assert_eq!(Read(&Partial), vec![D.clone()]);

	assert_eq!(Digest(&Partial), Digest(&Full));

	assert_eq!(Stored(&Partial), Stored(&Full));

	assert_eq!(Metadata(&Partial), Metadata(&Full));

	assert!(Metadata(&Partial).is_some());

	assert_eq!(
		LibraryStore::Foundation::Family::Snapshot::Fn(&Partial)
			.expect("partial snapshot")
			.Digest("Host_Entry")
			.expect("partial snapshot digest"),

		LibraryStore::Foundation::Family::Snapshot::Fn(&Full)
			.expect("full snapshot")
			.Digest("Host_Entry")
			.expect("full snapshot digest")
	);

	// The commitlog write set keeps the full logical replacement: the last
	// incremental write added the incoming key and removed the stale keys.
	let Log = Commitlog::Read(&Partial).expect("read commitlog");

	assert_eq!(Log.len(), 8, "every committed write appends one commitlog row");

	let Last = Log.last().expect("commitlog row");

	let Changes = LibraryStore::Flow::Fanout::Changes_Of::Fn(&Last.Writes);

	let Host = Changes
		.iter()
		.find(|Each| Each.Table == "Host_Entry")
		.expect("host entry change");

	assert_eq!(Host.Added, vec!["Tauri/d".to_string()]);

	assert_eq!(
		Host.Removed,

		vec!["Tauri/a".to_string(), "Tauri/c".to_string()]
	);

	// Empty/removed set: clearing through a replace equals a fresh store's
	// empty replace, including the zero-row digest and metadata, and repeating
	// the empty write is idempotent.
	assert_eq!(Write(&Partial, &[]), 0);

	assert_eq!(Write(&Full, &[]), 0);

	assert!(Read(&Partial).is_empty());

	assert!(Read(&Full).is_empty());

	assert_eq!(Digest(&Partial), Digest(&Full));

	assert_eq!(Stored(&Partial), Stored(&Full));

	assert_eq!(Metadata(&Partial), Metadata(&Full));

	assert_eq!(Write(&Partial, &[]), 0);

	assert_eq!(Write(&Full, &[]), 0);

	let _ = std::fs::remove_file(&Partial);

	let _ = std::fs::remove_file(&Full);

	// Derived publish equivalence: present, identical, add/change, remove.
	let Partial_Derived = Scratch("derived-incremental-partial");

	let Full_Derived = Scratch("derived-incremental-full");

	let Make = |Key:&str, Provenance:&str| {
		LibraryStore::Derived::Row::DerivedRowType {
			Kind:LibraryStore::Derived::Kind::DerivedKindEnum::DecisionPolicy,

			Key:Key.to_string(),

			Values:vec![
				LibraryStore::Derived::Column::DerivedColumn {
					Name:String::from("Kind"),

					Value:LibraryStore::Derived::Value::DerivedValueEnum::Text(
						String::from("Test"),
					),
				},

				LibraryStore::Derived::Column::DerivedColumn {
					Name:String::from("Key"),

					Value:LibraryStore::Derived::Value::DerivedValueEnum::Text(
						Key.to_string(),
					),
				},
			],

			Provenance:Provenance.to_string(),

			Source_Digest:String::new(),
		}
	};

	let One = Make("one", "Test.Derived");

	let Two = Make("two", "Test.Derived");

	let Changed_Two = Make("two", "Test.Derived.Changed");

	let Three = Make("three", "Test.Derived");

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(
			&Partial_Derived,

			&[One.clone(), Two.clone()]
		)
		.expect("publish derived"),

		2
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(
			&Partial_Derived,

			&[One.clone(), Two.clone()]
		)
		.expect("republish derived"),

		2
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(
			&Partial_Derived,

			&[One.clone(), Changed_Two.clone(), Three.clone()]
		)
		.expect("publish changed derived"),

		3
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Partial_Derived, &[Three.clone()])
			.expect("publish reduced derived"),

		1
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Full_Derived, &[Three.clone()])
			.expect("publish full derived"),

		1
	);

	let Partial_Rows = LibraryStore::Derived::Read::Fn(
		&Partial_Derived,

		LibraryStore::Derived::Kind::DerivedKindEnum::DecisionPolicy,
	)
	.expect("read partial derived");

	let Full_Rows = LibraryStore::Derived::Read::Fn(
		&Full_Derived,

		LibraryStore::Derived::Kind::DerivedKindEnum::DecisionPolicy,
	)
	.expect("read full derived");

	assert_eq!(Partial_Rows, Full_Rows);

	assert_eq!(Partial_Rows, vec![Three.clone()]);

	let Partial_Metadata = LibraryStore::Foundation::Family::Read_Metadata::Fn(
		&Partial_Derived,

		"Metadata/derived/DecisionPolicy",
	)
	.expect("read partial derived metadata");

	let Full_Metadata = LibraryStore::Foundation::Family::Read_Metadata::Fn(
		&Full_Derived,

		"Metadata/derived/DecisionPolicy",
	)
	.expect("read full derived metadata");

	assert_eq!(Partial_Metadata, Full_Metadata);

	// Derived metadata seals the same canonical digest owner the family tables
	// use, and the algorithm tag stays the derived contract tag.
	let Metadata_Value:serde_json::Value =
		LibraryStore::Foundation::Metadata::Decode(
			Partial_Metadata.as_deref().expect("derived metadata bytes"),
		)
		.expect("derived metadata");

	let Three_Bytes =
		LibraryStore::Derived::Codec::Encode(&Three).expect("encode three");

	assert_eq!(
		Metadata_Value["Digest"].as_str().map(str::to_string),

		Some(Hosted::Digest::Rows::Fn(&[(Three.Key.clone(), Three_Bytes,)]))
	);

	assert_eq!(
		Metadata_Value["DigestAlgorithm"].as_str(),

		Some(LibraryStore::Derived::Digest::Algorithm)
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Read_Metadata::Fn(
			&Partial_Derived,

			"Metadata/derived/DecisionPolicy/digest",
		)
		.expect("read partial derived digest"),

		LibraryStore::Foundation::Family::Read_Metadata::Fn(
			&Full_Derived,

			"Metadata/derived/DecisionPolicy/digest",
		)
		.expect("read full derived digest")
	);

	// Repeating the final publish is idempotent: rows and metadata stay equal.
	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Partial_Derived, &[Three.clone()])
			.expect("republish final derived"),

		1
	);

	assert_eq!(
		LibraryStore::Derived::Publish::Fn(&Full_Derived, &[Three])
			.expect("republish final full derived"),

		1
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Read_Metadata::Fn(
			&Partial_Derived,

			"Metadata/derived/DecisionPolicy",
		)
		.expect("reread partial derived metadata"),

		Partial_Metadata
	);

	assert_eq!(
		LibraryStore::Foundation::Family::Read_Metadata::Fn(
			&Full_Derived,

			"Metadata/derived/DecisionPolicy",
		)
		.expect("reread full derived metadata"),

		Full_Metadata
	);

	let _ = std::fs::remove_file(&Partial_Derived);

	let _ = std::fs::remove_file(&Full_Derived);
}

use LibraryStore::Flow::Commitlog;

use crate::Support::Shared::Scratch::Fn as Scratch;
