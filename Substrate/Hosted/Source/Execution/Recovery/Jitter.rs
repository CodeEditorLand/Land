//! # Hosted::Execution::Recovery::Jitter: deterministic bounded retry jitter
//!
//! ## Contract
//!
//! - `Jitter` MUST distinguish `None`, `Equal` and `Full`.
//! - `Apply(Base, Attempt, Seed)` MUST return `Base` for `None`; a delay in
//!   `0..=Base` for `Full`; and a delay in `Base / 2..=Base` for `Equal`.
//! - The result MUST be deterministic for the same `(Base, Attempt, Seed)` and
//!   total for every input (no panic, overflow or negative duration).
//!
//! ## Limits
//!
//! - Deterministic pseudo-random fraction, not a CSPRNG; the seed only
//!   de-synchronises retries of different operations or attempts.

/// How much jitter to apply to a bounded backoff delay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jitter {

	/// Keep the backoff delay exactly as computed.
	None,

	/// Wait half the base delay plus up to half more.
	Equal,

	/// Wait anywhere from zero up to the full base delay.
	Full,
}

impl Jitter {

	/// Every jitter mode in declaration order.
	pub const ALL:[Self; 3] = [Self::None, Self::Equal, Self::Full];

	/// The lowercase label of this jitter mode.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::None => "none",

			Self::Equal => "equal",

			Self::Full => "full",
		}
	}

	/// Apply this jitter mode to `Base` for the 1-based failed `Attempt` and
	/// caller `Seed`.
	pub fn Apply(
		self,

		Base:std::time::Duration,

		Attempt:u32,

		Seed:u64,
	) -> std::time::Duration {
		match self {
			Self::None => Base,

			Self::Full => Scale(Base, Fraction(Seed, Attempt)),

			Self::Equal => {
				let Half = Base / 2;

				Half.saturating_add(Scale(Base - Half, Fraction(Seed, Attempt)))
			},
		}
	}
}

/// A deterministic fraction in `0..=10_000` from `(Seed, Attempt)`.
fn Fraction(Seed:u64, Attempt:u32) -> u64 {

	let mut Mixed =
		Seed ^ u64::from(Attempt).wrapping_mul(0x9E37_79B9_7F4A_7C15);

	Mixed = Mixed.wrapping_add(0x9E37_79B9_7F4A_7C15);

	Mixed = (Mixed ^ (Mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);

	Mixed = (Mixed ^ (Mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

	Mixed ^= Mixed >> 31;

	Mixed % 10_001
}

/// Scale `Base` by a fraction in `0..=10_000` without overflow or panic.
fn Scale(Base:std::time::Duration, Fraction:u64) -> std::time::Duration {

	let Nanos = Base.as_nanos().saturating_mul(u128::from(Fraction)) / 10_000;

	std::time::Duration::from_nanos(Nanos.min(u128::from(u64::MAX)) as u64)
}
