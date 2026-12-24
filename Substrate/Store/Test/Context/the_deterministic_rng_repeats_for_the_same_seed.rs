//! # LibraryStore::Test::Context::the_deterministic_rng_repeats_for_the_same_seed: the deterministic rng repeats for the same seed
//!
//! ## Contract
//!
//! - `Fn` pins the `the_deterministic_rng_repeats_for_the_same_seed` case as authored.

use std::path::PathBuf;
use Operational::Context;
use LibraryStore::Flow::Reducer;
use crate::Support::Shared::Scratch::Fn as Scratch;

#[test]
fn Fn() {
	assert_eq!(Context::Random_At(42, 0), Context::Random_At(42, 0));

	assert_ne!(Context::Random_At(42, 0), Context::Random_At(42, 1));

	let mut Ctx = Context::Type::Anonymous();

	Ctx.Seed = 7;

	let First =
		Context::With(Ctx.clone(), || Ok(Context::Random())).expect("draw");

	let Second = Context::With(Ctx, || Ok(Context::Random())).expect("draw");

	assert_eq!(First, Second, "same seed, same first draw");

	assert_eq!(First, Context::Random_At(7, 0));
}
