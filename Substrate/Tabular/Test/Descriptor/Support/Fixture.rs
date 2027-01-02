//! # Tabular::Test::Descriptor::Support::Fixture: the fixture `Error` family descriptor used by descriptor tests

pub fn Fn() -> Descriptor {
	let Type = Tabular::Record::Descriptor::Ontology::Build(
		Tabular::Record::Descriptor::Ontology::Inputs {
			Name: "Error",

			Schema: "Land.Knowledge.Error/dev",

			Table: "Error",

			Subject: "Substrate/Store::Foundation::Error",

			Shard: "Foundation",

			Reads: &["Error"],

			Message: "every error names its boundary and code",

			Title: "Errors",

			Projection: Some("errors"),

			Visibility: "Public",

			Event: false,

			Field: &["ID", "Code"],

			Check: "Error_Consistent",

			Key_Mode: "Summary",
		},
	);

	Descriptor::New(
		Type,
		Tabular::Storage::Table::Structure::Fault::Error::Const,
		Tabular::Record::Descriptor::Hooks {
			Count,

			IDs,

			Rows,

			Eval,

			Consistent,
		},
	)
}

use std::path::Path;

use redb::TableHandle;
use Tabular::Record::Descriptor::RecordDescriptor as Descriptor;

use crate::Support::{
	Consistent::Fn as Consistent,
	Count::Fn as Count,
	Eval::Fn as Eval,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
