//! # Graph::Structure::Connective::Find: Connective::Find

/// The node with the given canonical key, when present.
pub fn Fn<'a>(Connective: &'a super::Struct, Key: &str) -> Option<&'a Node> {
	Connective.Body.Nodes.iter().find(|Each| Node_Key(Each) == Key)
}

use crate::Graph::Vocabulary::Node::{Key::Fn as Node_Key, Struct as Node};
