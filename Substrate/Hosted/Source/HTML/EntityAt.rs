//! # Hosted::HTML::EntityAt: whether text starts an entity reference
//!
//! ## Contract
//!
//! - `Fn(<Chars>, <Start>) -> bool`: whether `Chars[Start..]` is `#<digits>;`
//!   or `<alphanumeric>;`.
//!
//! ## Limits
//!
//! - Private to `HTML`; scans only the reference shape.

/// Whether `Chars[Start..]` is `#<digits>;` or `<alphanumeric>;`.
pub(in super::super) fn Fn(Chars: &[char], Start: usize) -> bool {
	let mut At = Start;

	if Chars.get(At) == Some(&'#') {
		At += 1;

		let Begin = At;

		while Chars.get(At).is_some_and(|Next| Next.is_ascii_digit()) {
			At += 1;
		}

		At > Begin && Chars.get(At) == Some(&';')
	} else {
		let Begin = At;

		while Chars.get(At).is_some_and(|Next| Next.is_ascii_alphanumeric()) {
			At += 1;
		}

		At > Begin && Chars.get(At) == Some(&';')
	}
}
