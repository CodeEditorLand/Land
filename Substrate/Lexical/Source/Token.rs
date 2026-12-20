//! # Lexical::Token: PascalCase tokenising and plural-tolerant comparison
//!
//! ## Contract
//!
//! - `Tokens` MUST split a PascalCase name into lowercase alphanumeric tokens;
//!   `Capitalise` MUST uppercase the first character and `Pascal` MUST
//!   capitalise each `-`/`_` part.
//! - `Same` MUST accept equal tokens and plural pairs (`s` / `es`).
//! - `Key` MUST lowercase, drop a leading `provide`/`prepare`, and keep only
//!   alphanumerics.
//!
//! ## Limits
//!
//! - Pure string helpers; no matching policy or scoring.

/// Splits a PascalCase name into lowercase tokens.
pub fn Tokens(Name:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let mut Current = String::new();

	for Char in Name.chars() {
		if Char.is_uppercase() && !Current.is_empty() {
			Out.push(Current.to_lowercase());

			Current.clear();
		}

		if Char.is_alphanumeric() {
			Current.push(Char);
		}
	}

	if !Current.is_empty() {
		Out.push(Current.to_lowercase());
	}

	Out
}

/// Capitalises the first character and keeps the rest unchanged.
pub fn Capitalise(Text:&str) -> String {

	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			First.to_uppercase().collect::<String>() + Chars.as_str()
		},

		None => String::new(),
	}
}

/// Splits on `-`/`_` and capitalises each part.
pub fn Pascal(Text:&str) -> String {

	let mut Out = Hosted::Text::Builder::New();

	for Part in Text.split(['-', '_']) {
		Out.Text(&Capitalise(Part));
	}

	Out.Finish()
}

/// True when two tokens are equal or differ only by a plural suffix.
pub fn Same(A:&str, B:&str) -> bool {

	if A == B {
		return true;
	}

	for (Short, Long) in [(A, B), (B, A)] {
		if format!("{}s", Short) == Long || format!("{}es", Short) == Long {
			return true;
		}
	}

	false
}

/// The whole-name key: lowercase alphanumeric, `provide`/`prepare` prefix
/// removed.
pub fn Key(Name:&str) -> String {

	let Lower = Name.to_lowercase();

	let Stem = Lower
		.strip_prefix("provide")
		.or_else(|| Lower.strip_prefix("prepare"))
		.unwrap_or(&Lower);

	Stem.chars().filter(|Char| Char.is_alphanumeric()).collect()
}
