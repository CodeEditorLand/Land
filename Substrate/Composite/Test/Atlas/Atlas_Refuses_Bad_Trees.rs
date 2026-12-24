//! # Composite::Test::Atlas::Atlas_Refuses_Bad_Trees

#[test]
fn Fn() {
	let Root = Node::New("Land", "Workspace", None, &[]);

	let Duplicate = Atlas::New(vec![Root.clone(), Root.clone()]);

	assert!(Duplicate.is_err(), "duplicate id must be refused");

	let Missing = Atlas::New(vec![Node::New(
		"Land/Orphan",
		"File",
		Some("Land/Missing"),
		&[],
	)]);

	assert!(Missing.is_err(), "missing parent must be refused");

	let Self_Parent = Atlas::New(vec![Node::New(
		"Land/Self",
		"File",
		Some("Land/Self"),
		&[],
	)]);

	assert!(Self_Parent.is_err(), "self-parent must be refused");

	let Cycle = Atlas::New(vec![
		Node::New("A", "Dir", Some("B"), &[]),
		Node::New("B", "Dir", Some("A"), &[]),
	]);

	assert!(Cycle.is_err(), "parent cycle must be refused");

	let Duplicate_Attribute = Atlas::New(vec![Node::New(
		"Land/File",
		"File",
		None,
		&[("kind", "one"), ("kind", "two")],
	)]);

	assert!(
		Duplicate_Attribute.is_err(),
		"duplicate attribute must be refused"
	);
}

use Composite::Structure::Atlas::{Atlas::Struct as Atlas, Node::Struct as Node};

use crate::Support::Sample::Fn as Sample;
