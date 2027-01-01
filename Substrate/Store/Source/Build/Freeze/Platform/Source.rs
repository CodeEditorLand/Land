//! # LibraryStore::Build::Freeze::Platform::Source: the platform.ts export scanner
//!
//! ## Contract
//!
//! - `Exports(Text) -> Vec<Export>`: return every `export const is*/has* =
//!   <expression>;` declaration of `vs/base/common/platform.ts` in source
//!   order, deduplicated by name.
//! - `MUST` skip `export const enum`, non-boolean exports (`LANGUAGE_DEFAULT`,
//!   `platform`, `userAgent`, ...) and commented lines.
//!
//! ## Limits
//!
//! - A declaration must fit one line and end with `;`; the pinned VS Code
//!   source writes every export that way. A future multi-line export would be
//!   skipped, which only removes a fold (never freezes a wrong value).

/// One boolean-looking `platform.ts` export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export {
	/// The exported identifier (`isWindows`, `isWebWorker`, ...).
	pub Name: String,

	/// The initializer expression, without the trailing `;`.
	pub Expression: String,
}

/// Scan `platform.ts` text for boolean-looking exports.
pub fn Exports(Text: &str) -> Vec<Export> {
	let mut Out: Vec<Export> = Vec::new();

	for Line in Text.lines() {
		let Line = Line.trim();

		let Some(Rest) = Line.strip_prefix("export const ") else {
			continue;
		};

		let Some((Name, Value)) = Rest.split_once('=') else {
			continue;
		};

		let Name = Name.trim();

		let Boolean = Name
			.strip_prefix("is")
			.or_else(|| Name.strip_prefix("has"))
			.and_then(|Each| Each.chars().next())
			.map(|Each| Each.is_ascii_uppercase())
			.unwrap_or(false);

		if !Boolean {
			continue;
		}

		if Out.iter().any(|Each| Each.Name == Name) {
			continue;
		}

		Out.push(Export {
			Name: Name.to_string(),

			Expression: Value.trim().trim_end_matches(';').trim().to_string(),
		});
	}

	Out
}
