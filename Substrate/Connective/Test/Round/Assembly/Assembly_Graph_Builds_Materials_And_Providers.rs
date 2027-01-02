//! # Connective::Test::Round::Assembly_Graph_Builds_Materials_And_Providers: assembly graph builds materials and providers

#[test]
fn Fn() {
	let Graph = Compositional::Graph::Fold::Assembly_Graph::Fn(
		"Core",
		&["Seal".to_string()],
		&["clock".to_string()],
		&["table".to_string()],
		&[],
	)
	.expect("assembly graph");

	assert_eq!(Graph.Body.Nodes.len(), 4);

	assert_eq!(Graph.Body.Connections.len(), 3);

	assert!(
		Compositional::Graph::Structure::Connective::Validate::Fn(&Graph)
			.is_ok()
	);

	assert!(Compositional::Graph::Structure::Connective::Check_Digest::Fn(
		&Graph
	));

	assert_eq!(
		Compositional::Graph::Structure::Connective::Closure::Fn(
			&Graph,
			&Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"assembly", "Core"
			)
			.expect("assembly node")
		)
		.len(),
		4
	);
}
