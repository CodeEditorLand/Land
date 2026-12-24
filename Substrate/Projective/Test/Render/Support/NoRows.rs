//! # Projective::Test::Render::Support::NoRows

pub fn Fn(_:&Path) -> Result<Vec<serde_json::Value>, String> { Ok(Vec::new()) }

use std::path::Path;
use Projective::File::Digest_Of::Fn as Digest_Of;
use Projective::Render::{
	Cell::Enum as Cell,
	Cell_Of::Fn as Cell_Of,
	Column::Struct as Column,
	Family::Fn as Family,
	Plan::Struct as Plan,
	Render::Fn as Render,
	Render_Cells::Fn as Render_Cells,
	Table::Fn as Table,
};
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::BodyOf::Fn as Body_Of;
use crate::Support::ZeroCount::Fn as Zero_Count;
use crate::Support::NoIds::Fn as No_Ids;
use crate::Support::NoEval::Fn as No_Eval;
use crate::Support::NoConsistent::Fn as No_Consistent;
