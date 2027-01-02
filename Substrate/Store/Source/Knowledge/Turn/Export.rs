//! # LibraryStore::Knowledge::Turn::Export: render one session's turns as JSONL lines: the redacted corpus export (records carry no personal paths)

/// Render one session's turns as JSONL lines: the redacted corpus export
/// (records carry no personal paths).
pub fn Fn(Store: &std::path::Path, Session: &str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	for Each in Read(Store)?.into_iter().filter(|Each| Each.Session == Session)
	{
		Out.Line(&S!(Try(serde_json::to_string(&Each)))?);
	}

	Ok(Out.Finish())
}

use super::*;
