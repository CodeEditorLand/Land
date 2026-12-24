//! # Constructive::Test::Registry::Support::GoodTemplate

pub fn Fn(_Knowledge:&std::path::Path) -> Result<String, String> {
	Ok(String::from("template"))
}

use Constructive::Registry::Fixpoint::{
	Fold::Fold_Registry::Fn as Fold_Registry,
	Settlement::Settlement_Registry::Fn as Settlement_Registry,
	Settlement::Settlement_Template::Fn as Settlement_Template,
};

use crate::Support::Generated::Fn as Generated;
use crate::Support::BadRender::Fn as Bad_Render;
use crate::Support::UnfoldableRender::Fn as Unfoldable_Render;
use crate::Support::Toggle::Const as Toggle;
use crate::Support::AlternatingRender::Fn as Alternating_Render;
