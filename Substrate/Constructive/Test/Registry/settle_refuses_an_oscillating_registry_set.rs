//! # Constructive::Test::Registry::settle_refuses_an_oscillating_registry_set

#[test]
fn Fn() {
	let mut Directives = Compositional::Build::Build::Struct::New();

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
	Settlement::Settlement_Registry::Fn as Settlement_Registry,
	Settlement::Settlement_Template::Fn as Settlement_Template,
};

use crate::Support::Generated::Fn as Generated;
use crate::Support::BadRender::Fn as Bad_Render;
use crate::Support::GoodTemplate::Fn as Good_Template;
use crate::Support::UnfoldableRender::Fn as Unfoldable_Render;
use crate::Support::Toggle::Const as Toggle;
use crate::Support::AlternatingRender::Fn as Alternating_Render;
