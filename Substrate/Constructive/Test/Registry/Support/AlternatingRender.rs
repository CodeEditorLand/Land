//! # Constructive::Test::Registry::Support::AlternatingRender

pub fn Fn(_Knowledge:&std::path::Path) -> Result<String, String> {
	if (Toggle.fetch_add(1, std::sync::atomic::Ordering::SeqCst) % 2) == 0 {
		Ok(Generated(1, &Projective::File::Digest_Of::Fn("a|b"), &[("a", "b")]))
	} else {
		Ok(Generated(1, &Projective::File::Digest_Of::Fn("c|d"), &[("c", "d")]))
	}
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
