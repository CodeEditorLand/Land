//! # Hosted::Predicate::Evaluate: one derived predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(&Predicate::HostedPredicateEnum, &str) ->
//!   Evaluation::PredicateEvaluationEnum`: evaluates `Exact`, `Prefix` and
//!   `Suffix` directly; `All` is `False` on the first `False` and `Unknown` if
//!   any part is `Unknown`; `Any` is `True` on the first `True` and `Unknown`
//!   if any part is `Unknown`; `Not` flips `True`/`False` and preserves
//!   `Unknown`.
//! - `MUST` answer `Unknown` for `Unsupported` for every method.
//! - Refuses to hide an unknown: `All` and `Any` return a definite answer only
//!   when every part they depend on was read (mechanism: `match` with the
//!   `Unknown` flag).
//!
//! ## Limits
//!
//! - Does not interpret `Unsupported`; it is never a prefix and never a
//!   rejection.

/// Evaluate one form against one method name.
pub fn Fn(
	Form: &Predicate,

	Method: &str,
) -> Evaluation::PredicateEvaluationEnum {
	match Form {
		Predicate::Exact(Text) => {
			match Text == Method {
				true => Evaluation::PredicateEvaluationEnum::True,

				false => Evaluation::PredicateEvaluationEnum::False,
			}
		},

		Predicate::Prefix(Text) => {
			match Method.starts_with(Text.as_str()) {
				true => Evaluation::PredicateEvaluationEnum::True,

				false => Evaluation::PredicateEvaluationEnum::False,
			}
		},

		Predicate::Suffix(Text) => {
			match Method.ends_with(Text.as_str()) {
				true => Evaluation::PredicateEvaluationEnum::True,

				false => Evaluation::PredicateEvaluationEnum::False,
			}
		},

		Predicate::All(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::PredicateEvaluationEnum::False => {
						return Evaluation::PredicateEvaluationEnum::False;
					},

					Evaluation::PredicateEvaluationEnum::Unknown => {
						Unknown = true;
					},

					Evaluation::PredicateEvaluationEnum::True => {},
				}
			}

			match Unknown {
				true => Evaluation::PredicateEvaluationEnum::Unknown,

				false => Evaluation::PredicateEvaluationEnum::True,
			}
		},

		Predicate::Any(Each) => {
			let mut Unknown = false;

			for One in Each {
				match Fn(One, Method) {
					Evaluation::PredicateEvaluationEnum::True => {
						return Evaluation::PredicateEvaluationEnum::True;
					},

					Evaluation::PredicateEvaluationEnum::Unknown => {
						Unknown = true;
					},

					Evaluation::PredicateEvaluationEnum::False => {},
				}
			}

			match Unknown {
				true => Evaluation::PredicateEvaluationEnum::Unknown,

				false => Evaluation::PredicateEvaluationEnum::False,
			}
		},

		Predicate::Not(One) => {
			match Fn(One, Method) {
				Evaluation::PredicateEvaluationEnum::True => {
					Evaluation::PredicateEvaluationEnum::False
				},

				Evaluation::PredicateEvaluationEnum::False => {
					Evaluation::PredicateEvaluationEnum::True
				},

				Evaluation::PredicateEvaluationEnum::Unknown => {
					Evaluation::PredicateEvaluationEnum::Unknown
				},
			}
		},

		Predicate::Unsupported(_) => {
			Evaluation::PredicateEvaluationEnum::Unknown
		},
	}
}

use super::{Evaluation, HostedPredicateEnum as Predicate};
