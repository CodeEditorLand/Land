//! # Hosted::ExtensionCompatibility::Answer::Compatibility::Is_Compatible: whether the compatibility answer is an unconditional accept

impl super::Enum {
	/// Whether the compatibility answer is an unconditional accept.
	pub fn Is_Compatible(&self) -> bool { matches!(self, Self::Compatible) }
}
