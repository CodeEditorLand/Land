//! # Graph::Vocabulary::Node::Name: Node::Name

impl Node {

	/// The node's name, independent of its kind.
	pub fn Name(&self) -> &str {
		match self {
			Node::Material(Name)

			| Node::Provider(Name)

			| Node::Operation(Name)

			| Node::Assembly(Name)

			| Node::Cell(Name)

			| Node::Rail(Name)

			| Node::Report(Name)

			| Node::Evidence(Name)

			| Node::Machine(Name)

			| Node::Cue(Name)

			| Node::Guard(Name)

			| Node::Activation(Name)

			| Node::Invocation(Name)

			| Node::Receipt(Name)

			| Node::Parameter(Name)

			| Node::Binding(Name)

			| Node::Check(Name)

			| Node::Capability(Name)

			| Node::Composition(Name)

			| Node::Route(Name)

			| Node::Manifest(Name)

			| Node::Error(Name)

			| Node::Telemetry(Name) => Name,
		}
	}
}

use super::Enum as Node;

use crate::Graph::Structure::Cell::Struct as Cell;
