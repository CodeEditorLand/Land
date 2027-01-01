//! # Graph::Structure::Connective: Connective

/// Typed body of one folded connective graph Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
	/// Every node, sorted by canonical key.
	pub Nodes: Vec<Node::Struct>,

	/// Every connection, sorted by canonical key.
	pub Connections: Vec<Connection::Struct>,

	/// The digest of the canonical graph text.
	pub Digest: Digest,
}

/// Validates one folded connective graph row body.
pub fn Validate_Connective(Body: &Body) -> Result<(), String> {
	for Each in &Body.Nodes {
		Node::Check::Fn(Each)?;
	}

	for Each in &Body.Connections {
		Connection::Check::Fn(Each)?;

		if !Body
			.Nodes
			.iter()
			.any(|Known| Node::Key::Fn(Known) == Node::Key::Fn(&Each.Body.From))
		{
			return Err(format!(
				"connection from `{}` starts at a missing node",
				Node::Key::Fn(&Each.Body.From)
			));
		}

		if !Body
			.Nodes
			.iter()
			.any(|Known| Node::Key::Fn(Known) == Node::Key::Fn(&Each.Body.To))
		{
			return Err(format!(
				"connection to `{}` ends at a missing node",
				Node::Key::Fn(&Each.Body.To)
			));
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ConnectiveKind,
	"GraphConnective",
	Body,
	Validate_Connective
);

/// Canonical folded connective graph Container row alias.
pub type Struct = ::Carrier::Container<ConnectiveKind>;

pub mod Check_Digest;

pub mod Closure;

pub mod Find;

pub mod Fold;

pub mod Has;

pub mod In;

pub mod Leaves;

pub mod Merge;

pub mod Neighbors;

pub mod Out;

pub mod Parse;

pub mod Roots;

pub mod Subgraph;

pub mod Text;

pub mod Validate;

use crate::Graph::{
	Structure::Connection,
	Vocabulary::{Digest::VocabularyDigest as Digest, Node},
};
