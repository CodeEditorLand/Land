//! # Graph::Structure::Connective::Check_Digest: Connective::Check_Digest

use super::Struct as Connective;
use crate::Graph::Vocabulary::Digest::Type as Digest;
use crate::Graph::Fold::Digest_Of::Fn as Digest_Of;

impl Connective {
	/// Whether the stored digest matches the canonical graph text.
	pub fn Check_Digest(&self) -> bool {
		self.Digest == Digest_Of(&self.Text())
	}
}
