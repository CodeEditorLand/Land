//! # Composite::Test::Atlas::Support::Sample: A small nested fixture.

pub fn Fn() -> Atlas {

	Atlas::New(vec![
		Node::New("Land", "Workspace", None, &[]),

		Node::New("Land/Element", "Directory", Some("Land"), &[]),

		Node::New(
			"Land/Element/Exchange",

			"Directory",

			Some("Land/Element"),

			&[("owner", "Exchange")],
		),

		Node::New(
			"Land/Element/Exchange/Cases.rs",

			"File",

			Some("Land/Element/Exchange"),

			&[("language", "Rust")],
		),
	])
	.expect("sample atlas")
}

use Composite::Structure::Atlas::{
	Atlas::Struct as Atlas,
	Node::Struct as Node,
};
