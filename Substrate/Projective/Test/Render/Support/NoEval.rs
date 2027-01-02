//! # Projective::Test::Render::Support::NoEval: an eval query that returns no value

pub fn Fn(_: &Path, _: &str) -> Result<Option<String>, String> { Ok(None) }

use std::path::Path;

use Projective::{
	File::Digest_Of::Fn as Digest_Of,
	Render::{
		Cell::Struct as Cell,
		Cell_Of::Fn as Cell_Of,
		Column::RenderColumn as Column,
		Family::Fn as Family,
		Plan::RenderPlanRow as Plan,
		Render::Fn as Render,
		Render_Cells::Fn as Render_Cells,
		Table::Fn as Table,
	},
};
use Tabular::Record::Descriptor::{
	Key_Mode::DescriptorKey_Mode as Key_Mode,
	RecordDescriptor as Descriptor,
};

use crate::Support::{
	BodyOf::Fn as Body_Of,
	NoConsistent::Fn as No_Consistent,
	NoIDs::Fn as No_IDs,
	NoRows::Fn as No_Rows,
	ZeroCount::Fn as Zero_Count,
};
