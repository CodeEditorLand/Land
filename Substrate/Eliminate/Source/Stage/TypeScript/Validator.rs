//! # Eliminate::Stage::TypeScript::Validator: the script error-count probe

/// Error codes and their counts for one candidate text, or `None` when the
/// checker cannot run.
pub type TypeScriptValidator =
	fn(
		&str,

		&std::path::Path,
	) -> Option<bbtree::unsync::BBTreeMap<String, usize>>;
