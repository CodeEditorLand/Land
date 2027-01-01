//! # Graph::Structure::Connective::Check_Digest: Connective::Check_Digest

/// Whether the stored digest matches the canonical graph text.
pub fn Fn(Connective: &super::Struct) -> bool {
	Connective.Body.Digest == Digest_Of(&Text(Connective))
}

use crate::Graph::{
	Fold::Digest_Of::Fn as Digest_Of,
	Structure::Connective::Text::Fn as Text,
	Vocabulary::Digest::VocabularyDigest as Digest,
};
