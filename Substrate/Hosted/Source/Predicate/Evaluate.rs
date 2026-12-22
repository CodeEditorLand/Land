//! # Hosted::Predicate::Evaluate: one derived predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(&Predicate::Enum, &str) -> Evaluation::Enum`: evaluates `Exact`,
//!   `Prefix` and `Suffix` directly; `All` is `False` on the first `False` and
//!   `Unknown` if any part is `Unknown`; `Any` is `True` on the first `True`
//!   and `Unknown` if any part is `Unknown`; `Not` flips `True`/`False` and
//!   preserves `Unknown`.
//! - `MUST` answer `Unknown` for `Unsupported` for every method.
//! - Refuses to hide an unknown: `All` and `Any` return a definite answer only
//!   when every part they depend on was read (mechanism: `match` with the
//!   `Unknown` flag).
//!
//! ## Limits
//!
//! - Does not interpret `Unsupported`; it is never a prefix and never a
//!   rejection.

use super::{Enum as Predicate, Evaluation};

/// Evaluate one form against one method name.
pub fn Fn(Form:&Predicate, Method:&str) -> Evaluation::Enum {

	match Form {
		Predicate::Exact(Text) => {
			match Text == Method {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Prefix(Text) => {
			match Method.starts_with(Text.as_str()) {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Suffix(Text) => {
			match Method.ends_with(Text.as_str()) {
				true => Evaluation::Enum::True,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::All(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::Enum::False => {
						return Evaluation::Enum::False;
					},

					Evaluation::Enum::Unknown => {
						Unknown = true;
					},

					Evaluation::Enum::True => {},
				}
			}

			match Unknown {
				true => Evaluation::Enum::Unknown,

				false => Evaluation::Enum::True,
			}
		},

		Predicate::Any(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::Enum::True => {
						return Evaluation::Enum::True;
					},

					Evaluation::Enum::Unknown => {
						Unknown = true;
					},

					Evaluation::Enum::False => {},
				}
			}

			match Unknown {
				true => Evaluation::Enum::Unknown,

				false => Evaluation::Enum::False,
			}
		},

		Predicate::Not(One) => {
			match Fn(One, Method) {
				Evaluation::Enum::True => Evaluation::Enum::False,

				Evaluation::Enum::False => Evaluation::Enum::True,

				Evaluation::Enum::Unknown => Evaluation::Enum::Unknown,
			}
		},

		Predicate::Unsupported(_) => Evaluation::Enum::Unknown,
	}
}
