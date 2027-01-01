//! # Graph::Vocabulary::Node::Parse: Node::Parse

/// Parse a node from `kind:name`, the same form `Key` emits.
///
/// The name must pass `Check`: non-empty, free of `:`/`|` key delimiters
/// and free of control characters.
pub fn Fn(Text: &str) -> Option<super::Struct> {
	let (Kind, Name) = Text.split_once(':')?;

	let Out = super::From_Kind::Fn(Kind, Name)?;

	super::Check::Fn(&Out).ok()?;

	Some(Out)
}
