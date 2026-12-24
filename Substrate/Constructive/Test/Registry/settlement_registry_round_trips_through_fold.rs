//! # Constructive::Test::Registry::settlement_registry_round_trips_through_fold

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
	let One = Projective::File::Digest_Of::Fn("a|b\nc|d");

	let Files = vec![(String::from("One.rs"), 2usize, One.clone())];

	let Text = Settlement_Registry(&Files).expect("renders");

	let (Count, _Digest, Rows) = Fold_Registry(&Text).expect("folds");

	assert_eq!(Count, 1);

	assert_eq!(
		Rows,
		vec![vec![String::from("One.rs"), String::from("2"), One]]
	);
}
