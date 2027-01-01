//! # Composite::Test::Atlas::Support::Sample: A small nested fixture.

pub fn Fn() -> Atlas {

	Atlas::New(vec![
		Node::New::Fn("Land", "Workspace", None, &[]),

		Node::New::Fn("Land/Element", "Directory", Some("Land"), &[]),

		Node::New::Fn(
			"Land/Element/Exchange",

			"Directory",

			Some("Land/Element"),

			&[("owner", "Exchange")],
		),

		Node::New::Fn(
			"Land/Element/Exchange/Cases.rs",

			"File",

			Some("Land/Element/Exchange"),

			&[("language", "Rust")],
		),
	])
	.expect("sample atlas")
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node,
};
