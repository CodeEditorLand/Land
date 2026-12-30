//! # Tabular::Test::Descriptor::Support::Fixture

pub fn Fn() -> Descriptor {
	Descriptor {
		Name:"Error",

		Schema:"Land.Knowledge.Error/dev",

		Table:Tabular::Storage::Table::Structure::Fault::Error::Const,

		Subject:"Substrate/Store::Foundation::Error",

		Shard:"Foundation",

		Reads:&["Error"],

		Message:"every error names its boundary and code",

		Title:"Errors",

		Projection:Some("errors"),

		Visibility:"Public",

		Event:false,

		Field:&["ID", "Code"],

		Check:"Error_Consistent",

		Count,

		IDs,

		Key_Mode:Key_Mode::Summary,

		Rows,

		Eval,

		Consistent,
	}
}

use std::path::Path;

use redb::TableHandle;
use Tabular::Record::Descriptor::{
	Key_Mode::Enum as Key_Mode,
	Struct as Descriptor,
};

use crate::Support::{
	Consistent::Fn as Consistent,
	Count::Fn as Count,
	Eval::Fn as Eval,
	IDs::Fn as IDs,
	Rows::Fn as Rows,
};
