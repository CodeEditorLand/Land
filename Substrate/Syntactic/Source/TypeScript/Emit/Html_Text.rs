//! # Syntactic::TypeScript::Emit::Html_Text: escaped HTML text

/// Escape one text node for HTML.
pub fn Fn(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len());

	for Character in Text.chars() {
		match Character {
			'&' => Out.push_str("&amp;"),

			'<' => Out.push_str("&lt;"),

			'>' => Out.push_str("&gt;"),

			'"' => Out.push_str("&quot;"),

			'\'' => Out.push_str("&#39;"),

			Each => Out.push(Each),
		}
	}

	Out
}
