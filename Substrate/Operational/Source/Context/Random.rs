//! # Operational::Context::Random: the next deterministic value
//!
//! ## Contract
//!
//! - `Fn() -> u64` MUST return the next deterministic value for the current
//!   context (never external entropy): each call advances the draw counter for
//!   the `With` scope.
//!
//! ## Limits
//!
//! - Deterministic; no external entropy.

/// The next deterministic value for the current context (never external
/// entropy): each call advances the draw counter for the `With` scope.
pub fn Fn() -> u64 {

	let Seed = super::Current::Fn().Body.Seed;

	let Draw = super::Support::Local::Draws.with(|Cell| {
		let Draw = Cell.get();

		Cell.set(Draw + 1);

		Draw
	});

	super::Random_At::Fn(Seed, Draw)
}
