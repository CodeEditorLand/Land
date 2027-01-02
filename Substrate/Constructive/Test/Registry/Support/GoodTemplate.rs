//! # Constructive::Test::Registry::Support::GoodTemplate: a render that returns the fixed `template` text

pub fn Fn(_Knowledge: &std::path::Path) -> Result<String, String> {
	Ok(String::from("template"))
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
	Toggle::Const as Toggle,
	UnfoldableRender::Fn as Unfoldable_Render,
};
