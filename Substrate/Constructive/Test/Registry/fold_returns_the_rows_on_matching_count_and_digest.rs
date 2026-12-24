//! # Constructive::Test::Registry::fold_returns_the_rows_on_matching_count_and_digest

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
	let Digest = Projective::File::Digest_Of::Fn("a|b\nc|d");

	let Text = Generated(2, &Digest, &[("a", "b"), ("c", "d")]);

	let (Count, Got, Folded) = Fold_Registry(&Text).expect("folds");

	assert_eq!(Count, 2);

	assert_eq!(Got, Digest);

	assert_eq!(
		Folded,
		vec![
			vec![String::from("a"), String::from("b")],
			vec![String::from("c"), String::from("d")],
		]
	);
}
