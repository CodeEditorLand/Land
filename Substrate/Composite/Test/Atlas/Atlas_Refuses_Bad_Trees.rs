//! # Composite::Test::Atlas::Atlas_Refuses_Bad_Trees

#[test]
fn Fn() {

	let Root = Node::New::Fn("Land", "Workspace", None, &[]);

	assert!(
		Atlas::New(vec![Root.clone(), Root.clone()]).is_err(),

		"duplicate id must be refused"
	);

	assert!(
		Atlas::New(vec![Node::New::Fn(
			"Land/Orphan",

			"File",

			Some("Land/Missing"),

			&[],
		)])
		.is_err(),

		"missing parent must be refused"
	);

	assert!(
		Atlas::New(vec![Node::New::Fn(
			"Land/Self",

			"File",

			Some("Land/Self"),

			&[],
		)])
		.is_err(),

		"self-parent must be refused"
	);

	assert!(
		Atlas::New(vec![
			Node::New::Fn("A", "Dir", Some("B"), &[]),

			Node::New::Fn("B", "Dir", Some("A"), &[]),
		])
		.is_err(),

		"parent cycle must be refused"
	);

	assert!(
		Atlas::New(vec![Node::New::Fn(
			"Land/File",

			"File",

			None,

			&[("kind", "one"), ("kind", "two")],
		)])
		.is_err(),

		"duplicate attribute must be refused"
	);

	assert!(
		Node::Check::Fn(&Node::New::Fn(
			"Land/File",

			"File",

			Some("Land|Parent"),

			&[],
		))
		.is_err(),

		"pipe in parent must be refused"
	);

	assert!(
		Node::Check::Fn(&Node::New::Fn(
			"Land/File",

			"File",

			None,

			&[("kind", "one,two")],
		))
		.is_err(),

		"comma in attribute value must be refused"
	);
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node,
};

use crate::Support::Sample::Fn as Sample;
