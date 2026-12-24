//! # Constructive::Test::Registry::fold_refuses_count_digest_and_shape_faults

#[test]
fn Fn() {
	assert!(
		Fold_Registry(&Generated(
			2,
			&Projective::File::Digest_Of::Fn("a|b"),
			&[("a", "b")]
		))
		.expect_err("count")
		.contains("COUNT")
	);

	assert!(
		Fold_Registry(&Generated(1, "0000", &[("a", "b")]))
			.expect_err("digest")
			.contains("DIGEST")
	);

	assert!(
		Fold_Registry("pub const COUNT:usize = 0;")
			.expect_err("all")
			.contains("ALL")
	);

	assert!(
		Fold_Registry("not rust {")
			.expect_err("parse")
			.contains("does not parse")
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
