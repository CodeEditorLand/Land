//! # Reactive::Schedule::Due::Is_Due: compare a schedule time with now
//!
//! ## Contract
//!
//! - `Fn(<At>, <Now>) -> bool` MUST compare an instant as `<= Now`; an
//!   `Every:<seconds>` with no `@` is due; an `Every:<seconds>@<instant>` is
//!   due when `<instant> <= Now`.
//!
//! ## Limits
//!
//! - Parsed instants are compared; unparsable instants fall back to text order.

/// Whether a schedule time is due at `Now`: an instant compares `<= Now`; an
/// `Every:<seconds>` with no `@` is due; an `Every:<seconds>@<instant>` is due
/// when `<instant> <= Now`.
pub fn Fn(At: &str, Now: &str) -> bool {
	let Instant = match At.strip_prefix("Every:") {
		Some(Rest) => {
			match Rest.split_once('@') {
				Some((_, Next)) => Next,

				None => return true,
			}
		},

		None => At,
	};

	match (
		super::super::Calendar::Convert::Epoch::Fn(Instant),
		super::super::Calendar::Convert::Epoch::Fn(Now),
	) {
		(Some(Due), Some(Current)) => Due <= Current,

		(None, Some(_)) => false,

		_ => Instant <= Now,
	}
}
