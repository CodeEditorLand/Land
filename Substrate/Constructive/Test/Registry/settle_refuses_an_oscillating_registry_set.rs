//! # Constructive::Test::Registry::settle_refuses_an_oscillating_registry_set: settle refuses an oscillating registry set

#[test]
fn Fn() {
	let mut Directives = Compositional::Build::Build::BuildBuild::New();

	let Fault = Constructive::Registry::Fixpoint::Settle::Fn(
		&mut Directives,
		std::path::Path::new("missing.redb"),
		None,
		&[("Flip.rs", Alternating_Render, Good_Template)],
	)
	.expect_err("an oscillating set refuses");

	assert!(
		Fault.contains("did not settle in 8 passes"),
		"the refusal names the settlement bound: {Fault}"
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
