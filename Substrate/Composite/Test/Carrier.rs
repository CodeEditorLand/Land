//! # Composite::Test::Carrier: atlas node row and parent link behavior

#[test]
fn Atlas_Node_Row_And_Parent_Link_Resolve() {

	let Node = Composite::Structure::Atlas::Node::New::Fn(
		"n",

		"k",

		Some("p"),

		&[],
	);

	assert!(Node.Validate().is_ok());

	let Link =
		Composite::Carrier::AtlasNode_Parent_Link(&Node).expect("parent link");

	assert_eq!(Link.Source(), Node.NoticeID);

	assert_eq!(Link.Target(), "p");
}
