//! # Composite::Test::Carrier: atlas node row and parent link behavior

#[test]
fn Atlas_Node_Row_And_Parent_Link_Resolve() {
	let Node = Composite::Structure::Atlas::Node::AtlasNode {
		ID: String::from("n"),
		Kind: String::from("k"),
		Parent: Some(String::from("p")),
		Attributes: Vec::new(),
	};

	let Row = Composite::Carrier::AtlasNode_From(&Node);

	assert!(Row.Validate().is_ok());

	let Link =
		Composite::Carrier::AtlasNode_Parent_Link(&Row).expect("parent link");

	assert_eq!(Link.Source(), Row.NoticeID);

	assert_eq!(Link.Target(), "p");
}
