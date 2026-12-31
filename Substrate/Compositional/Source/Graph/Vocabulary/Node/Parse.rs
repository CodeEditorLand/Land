//! # Graph::Vocabulary::Node::Parse: Node::Parse

impl Node {
	/// Parse a node from `kind:name`, the same form `Key` emits.
	///
	/// The name must pass `Check`: non-empty, free of `:`/`|` key delimiters
	/// and free of control characters.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Kind, Name) = Text.split_once(':')?;

		let Out = Self::From_Kind(Kind, Name)?;

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::VocabularyNode as Node;
