//! # Constructive::Test::Registry::settle_refuses_a_render_error_with_its_file_name: settle refuses a render error with its file name

#[test]
fn Fn() {
	let mut Directives = Compositional::Build::Build::BuildBuild::New();

	let Fault = Constructive::Registry::Fixpoint::Settle::Fn(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Bad.rs", Bad_Render, Good_Template)],
	)
	.expect_err("a render error refuses");

	assert!(
		Fault.contains("Bad.rs") && Fault.contains("boom"),
		"the refusal names the file and the error: {Fault}"
	);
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
	UnfoldableRender::Fn as Unfoldable_Render,
};
