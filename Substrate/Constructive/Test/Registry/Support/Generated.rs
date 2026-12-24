//! # Constructive::Test::Registry::Support::Generated

pub fn Fn(Count:usize, Digest:&str, Rows:&[(&str, &str)]) -> String {
	let Pairs:Vec<String> =
		Rows.iter().map(|(A, B)| format!("({A:?}, {B:?})")).collect();

	format!(
		"pub const DIGEST:&str = {Digest:?};\n\npub const COUNT:usize = {Count};\n\npub const ALL:&[(&str, &str)] = &[{}];\n",
		Pairs.join(", ")
	)
}

use Constructive::Registry::Fixpoint::{
	Fold::Fold_Registry::Fn as Fold_Registry,
	Settlement::Settlement_Registry::Fn as Settlement_Registry,
	Settlement::Settlement_Template::Fn as Settlement_Template,
};

use crate::Support::BadRender::Fn as Bad_Render;
use crate::Support::GoodTemplate::Fn as Good_Template;
use crate::Support::UnfoldableRender::Fn as Unfoldable_Render;
use crate::Support::Toggle::Const as Toggle;
use crate::Support::AlternatingRender::Fn as Alternating_Render;
