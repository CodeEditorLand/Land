//! # Hosted::Code::EnvKey: whether an env key is in a named namespace
//!
//! ## Contract
//!
//! - `Fn(<Key>, <Prefixes>) -> bool`: true when `Key` is a prefix followed by
//!   an uppercase letter or digit, then only alphanumerics and `_`.
//! - `MUST` require the first tail character to be an ASCII uppercase letter or
//!   digit (mechanism: `is_ascii_uppercase || is_ascii_digit`).
//!
//! ## Limits
//!
//! - ASCII only; non-ASCII letters never qualify.
//! - A key equal to a prefix is rejected (the tail is empty).

/// Whether a key is in one of the named env namespaces: a prefix followed by
/// an uppercase letter or digit, with only alphanumerics/underscore after it.
pub fn Fn(Key:&str, Prefixes:&[&str]) -> bool {

	for Prefix in Prefixes {
		if let Some(Tail) = Key.strip_prefix(Prefix) {
			let mut Chars = Tail.chars();

			if let Some(First) = Chars.next() {
				if (First.is_ascii_uppercase() || First.is_ascii_digit())

					&& Chars
						.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')

				{
					return true;
				}
			}
		}
	}

	false
}
