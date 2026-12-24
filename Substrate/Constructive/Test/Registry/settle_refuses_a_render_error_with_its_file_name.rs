//! # Constructive::Test::Registry::settle_refuses_a_render_error_with_its_file_name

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

#[test]
fn Fn() {
	let mut Directives = Compositional::Build::Build::Struct::New();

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
