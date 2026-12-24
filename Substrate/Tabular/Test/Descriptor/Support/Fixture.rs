//! # Tabular::Test::Descriptor::Support::Fixture

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::Count::Fn as Count;
use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Consistent::Fn as Consistent;

pub fn Fn() -> Descriptor {
	Descriptor {
		Name:"Error",
		Schema:"Land.Knowledge.Error/dev",
		Table:Tabular::Storage::Table::Structure::Fault::Error::Const,
		Subject:"Substrate/Store::Foundation::Error",
		Reads:&["Error"],
		Message:"every error names its boundary and code",
		Title:"Errors",
		Projection:Some("errors"),
		Visibility:"Public",
		Event:false,
		Field:&["Id", "Code"],
		Check:"Error_Consistent",
		Count,
		IDs,
		Key_Mode:Key_Mode::Summary,
		Rows,
		Eval,
		Consistent,
	}
}
