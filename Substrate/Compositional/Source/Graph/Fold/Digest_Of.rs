//! # Graph::Fold::Digest_Of: Digest_Of

/// SHA-256 of canonical text as lowercase hex.
pub fn Fn(Text: &str) -> Digest { Kernel::Identity::DigestOf::Fn(Text) }

use crate::Graph::{
	Fold::Digest_Of::Fn as Digest_Of,
	Vocabulary::Digest::VocabularyDigest as Digest,
};
