//! # Graph::Structure::Cell::Digest: Cell::Digest

/// The cell's stable digest over its canonical description.
pub fn Fn(Cell: &super::Struct) -> Digest { Digest_Of(&Text(Cell)) }

use crate::Graph::{
	Fold::Digest_Of::Fn as Digest_Of,
	Structure::Cell::Text::Fn as Text,
	Vocabulary::Digest::VocabularyDigest as Digest,
};
