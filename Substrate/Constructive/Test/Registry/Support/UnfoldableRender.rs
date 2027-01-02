//! # Constructive::Test::Registry::Support::UnfoldableRender: a render returning only `COUNT = 0`, which cannot fold

pub fn Fn(_Knowledge: &std::path::Path) -> Result<String, String> {
	Ok(String::from("pub const COUNT:usize = 0;"))
}

use Constructive::Registry::Fixpoint::{
	Fold::Fold_Registry::Fn as Fold_Registry,
	Settlement::{
		Settlement_Registry::Fn as Settlement_Registry,
		Settlement_Template::Fn as Settlement_Template,
	},
};

use crate::Support::{
	AlternatingRender::Fn as Alternating_Render,
	BadRender::Fn as Bad_Render,
	Generated::Fn as Generated,
	GoodTemplate::Fn as Good_Template,
	Toggle::Const as Toggle,
};
