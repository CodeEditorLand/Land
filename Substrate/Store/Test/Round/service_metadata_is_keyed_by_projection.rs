//! # LibraryStore::Test::Round::service_metadata_is_keyed_by_projection: service metadata is keyed by projection
//!
//! ## Contract
//!
//! - `Fn` pins the `service_metadata_is_keyed_by_projection` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("metadata");

	let Row = LibraryStore::Contract::Service::Type {
		Dependents: 572,

		Derivation: String::from("oxc:createDecorator"),

		ID: String::from("fileService"),

		Line: Some(26),

		Module: String::from("vs/platform/files/common/files.ts"),

		Resolution: LibraryStore::Contract::Service::Resolution {
			Evidence: String::from("createDecorator('fileService')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side: String::from("both"),

		SourceSHA256: Some(String::from("abc")),

		Symbol: String::from("IFileService"),

		Type: String::new(),
	};

	LibraryStore::Contract::Service::Write_With::Fn(
		&Fixture.Store(),
		&[Row.clone()],
		1,
		0,
		"test",
		"services",
	)
	.expect("writes services");

	// Another projection's metadata, written under the shared single-projection
	// key.
	{
		let Inner = redb::Database::open(Fixture.Store()).expect("opens");

		let Write = Inner.begin_write().expect("write");

		{
			let mut At =
				Write.open_table(Tabular::Storage::Table::Foundation::Identity::Metadata::Const).expect("table");

			At.insert(
				Tabular::Storage::Table::Foundation::Identity::MetadataKey::Const,

				br#"{"Schema":"Other/0"}"#.as_slice(),
			)
			.expect("insert");
		}

		Write.commit().expect("commit");
	}

	// Writing the service projection again must not overwrite the other
	// projection.
	LibraryStore::Contract::Service::Write_With::Fn(
		&Fixture.Store(),
		&[Row],
		1,
		0,
		"test",
		"services",
	)
	.expect("rewrites services");

	let Inner = redb::Database::open(Fixture.Store()).expect("opens");

	let Read = Inner.begin_read().expect("read");

	let At = Read
		.open_table(
			Tabular::Storage::Table::Foundation::Identity::Metadata::Const,
		)
		.expect("table");

	assert_eq!(
		At.get(
			Tabular::Storage::Table::Foundation::Identity::MetadataKey::Const
		)
		.expect("reads")
		.expect("other projection's metadata survives")
		.value(),
		br#"{"Schema":"Other/0"}"#
	);

	assert!(
		At.get(Tabular::Storage::Table::Metadata_For::Fn("services").as_str())
			.expect("reads")
			.is_some(),
		"the service projection's metadata is keyed by its projection"
	);
}

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use crate::Support::Shared::Fixture::Struct as Fixture;
