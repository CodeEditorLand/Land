//! # Constructive::Test::Registry::settle_refuses_a_registry_that_does_not_fold: settle refuses a registry that does not fold

#[test]
fn Fn() {
	let mut Directives = Compositional::Build::Build::BuildBuild::New();

	let Fault = Constructive::Registry::Fixpoint::Settle::Fn(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Bad.rs", Unfoldable_Render, Good_Template)],
	)
	.expect_err("an unfolded registry refuses");

	assert!(
		Fault.contains("Bad.rs") && Fault.contains("fold:"),
		"the refusal names the file and the fold fault: {Fault}"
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
