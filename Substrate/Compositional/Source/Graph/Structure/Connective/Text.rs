//! # Graph::Structure::Connective::Text: Connective::Text

/// The canonical graph text that the digest covers.
pub fn Fn(Connective:&super::Struct) -> String {

	Canonical(&Connective.Body.Nodes, &Connective.Body.Connections)
}

use crate::Graph::Fold::Canonical::Fn as Canonical;
