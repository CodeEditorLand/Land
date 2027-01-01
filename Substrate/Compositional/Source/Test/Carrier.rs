//! # Compositional::Test::Carrier: canonical graph rows and ContainerGraph projection

#[test]
fn Fn() {
	let Node =
		crate::Graph::Vocabulary::Node::From_Kind::Fn("material", "surface")
			.expect("material node");

	let Provider =
		crate::Graph::Vocabulary::Node::From_Kind::Fn("provider", "clock")
			.expect("provider node");

	let Graph = crate::Graph::Structure::Connective::Fold::Fn(
		vec![Node.clone(), Provider.clone()],
		vec![crate::Graph::Structure::Connection::New::Fn(
			Node,
			crate::Graph::Vocabulary::Edge::VocabularyEdge::Uses,
			Provider,
		)],
	)
	.expect("fold");

	assert!(crate::Graph::Structure::Connective::Validate::Fn(&Graph).is_ok());

	let Projection = crate::Carrier::Container_Graph(&Graph);

	assert_eq!(Projection.Containers.len(), 2);

	assert_eq!(Projection.Links.len(), 1);

	assert_eq!(
		crate::Carrier::Edge_Relation(
			crate::Graph::Vocabulary::Edge::VocabularyEdge::Uses
		),
		::Carrier::RelationKind::Enum::References
	);
}
