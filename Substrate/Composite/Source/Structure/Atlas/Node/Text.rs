//! # Composite::Structure::Atlas::Node::Text: Node::Text

/// The node's canonical single-line form.
pub fn Fn(Node:&super::Struct) -> String {

	let Attributes:Vec<String> = Node
		.Body
		.Attributes
		.iter()
		.map(|(Key, Value)| format!("{Key}={Value}"))
		.collect();

	format!(
		"{}|{}|{}|{}",

		Node.Body.ID,

		Node.Body.Kind,

		Node.Body.Parent.as_deref().unwrap_or(""),

		Attributes.join(",")
	)
}
