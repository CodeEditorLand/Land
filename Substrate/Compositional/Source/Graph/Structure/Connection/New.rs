//! # Graph::Structure::Connection::New: Connection::New

/// Build one connection row.
pub fn Fn(From:Node, Edge:Edge, To:Node) -> super::Struct {

	let Key = format!(
		"{}|{}|{}",

		Node_Key(&From),

		Edge.As_Str(),

		Node_Key(&To)
	);

	let mut Row = super::ConnectionKind::Row_Of(Key, super::Body { Edge, From, To });

	Row.Origin = ::Carrier::OriginFields {
		Generator:String::from("Compositional::Graph::Structure::Connection"),
		..Default::default()
	};

	Row
}

use crate::Graph::Vocabulary::{
	Edge::VocabularyEdge as Edge,
	Node::{Key::Fn as Node_Key, Struct as Node},
};

use ::Carrier::ContainerRow;
