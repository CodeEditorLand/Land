//! # Constructive::Test::Registry::Support::Toggle: the atomic call counter shared by the alternating render

pub static Const: std::sync::atomic::AtomicUsize =
	std::sync::atomic::AtomicUsize::new(0);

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
	UnfoldableRender::Fn as Unfoldable_Render,
};
