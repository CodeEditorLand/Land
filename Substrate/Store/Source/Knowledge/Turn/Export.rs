//! # LibraryStore::Knowledge::Turn::Export

/// Render one session's turns as JSONL lines: the redacted corpus export
/// (records carry no personal paths).
pub fn Fn(Store:&std::path::Path, Session:&str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::Struct::New();

	for Each in Read(Store)?.into_iter().filter(|Each| Each.Session == Session)
	{
		let Line = S!(Try(serde_json::to_string(&Each)))?;

		Out.Line(&Line);
	}

	Ok(Out.Finish())
}

use super::*;
