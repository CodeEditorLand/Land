//! # Spatial::Test::Cell::Support::Root: the S2 root cell key `1 << 60`

pub const Const: u64 = 1u64 << 60;

use Spatial::Cell::{
	Address::{
		Face::Fn as Face,
		Key::Fn as Key,
		Level::Fn as Level,
		Parse_Key::Fn as Parse_Key,
		Token::Fn as Token,
	},
	Embed::{
		Cell_Of_Hash::Fn as Cell_Of_Hash,
		Cell_Of_Path::Fn as Cell_Of_Path,
		Hash::Fn as Hash,
		Key_Of::Fn as Key_Of,
		Key_Of_Path::Fn as Key_Of_Path,
		Part_Levels::Const as Part_Levels,
	},
	Region::{
		Cover::Fn as Cover,
		Path_Cells::Fn as Path_Cells,
		Validate_Path::Fn as Validate_Path,
		Validate_Region::Fn as Validate_Region,
	},
	Tree::{
		Child::Fn as Child,
		Contains::Fn as Contains,
		Parent::Fn as Parent,
		Range::Fn as Range,
		Range_Of::Fn as Range_Of,
	},
};
