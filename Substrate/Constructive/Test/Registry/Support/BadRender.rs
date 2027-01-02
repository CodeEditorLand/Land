//! # Constructive::Test::Registry::Support::BadRender: a render that always fails with `boom`

pub fn Fn(_Knowledge: &std::path::Path) -> Result<String, String> {
	Err(String::from("boom"))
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
	Generated::Fn as Generated,
	GoodTemplate::Fn as Good_Template,
	Toggle::Const as Toggle,
	UnfoldableRender::Fn as Unfoldable_Render,
};
