//! # Constructive::Test::Registry::settlement_template_names_the_table_and_every_file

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
	let Files = vec![(
		String::from("One.rs"),
		1usize,
		Projective::File::Digest_Of::Fn("a|b"),
	)];

	let Text = Settlement_Template(&Files).expect("renders");

	assert!(Text.contains("Table = Settlement"));

	assert!(Text.contains("One.rs"));

	assert!(Text.contains("1usize"));
}
