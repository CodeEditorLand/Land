//! # Spatial::Test::Cell::Hash_And_Cell_Of_Hash_Are_Deterministic: hash and cell of hash are deterministic

#[test]
fn Fn() {
	assert_eq!(Hash(""), 0xCBF29CE484222325);

	assert_eq!(Hash("a"), 0xAF63DC4C8601EC8C);

	assert_eq!(Cell_Of_Hash(Hash("RendererMain"), 0), Root);

	assert_eq!(
		Cell_Of_Hash(Hash("RendererMain"), 1),
		Parse_Key(&Key_Of("RendererMain", 1)).expect("key parses")
	);

	assert_eq!(Key_Of("RendererMain", 1).len(), 16);

	assert_eq!(Key_Of("RendererMain", 1), Key_Of("RendererMain", 1));

	assert_eq!(
		Cell_Of_Hash(Hash("RendererMain"), 99),
		Cell_Of_Hash(Hash("RendererMain"), 30)
	);

	assert_ne!(Key_Of("RendererMain", 1), Key_Of("RendererExtHost", 1));
}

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

use crate::Support::Root::Const as Root;
