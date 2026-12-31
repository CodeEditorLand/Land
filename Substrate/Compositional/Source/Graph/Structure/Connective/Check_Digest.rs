//! # Graph::Structure::Connective::Check_Digest: Connective::Check_Digest

impl Connective {
	/// Whether the stored digest matches the canonical graph text.
	pub fn Check_Digest(&self) -> bool {
		self.Digest == Digest_Of(&self.Text())
	}
}

use super::StructureConnective as Connective;
use crate::Graph::{
	Fold::Digest_Of::Fn as Digest_Of,
	Vocabulary::Digest::VocabularyDigest as Digest,
};
