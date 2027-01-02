//! # Projective::Test::Render::Support::NoIDs: an ids query that returns no ids

pub fn Fn(_: &Path) -> Result<Vec<String>, String> { Ok(Vec::new()) }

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
	NoEval::Fn as No_Eval,
	NoRows::Fn as No_Rows,
	ZeroCount::Fn as Zero_Count,
};
