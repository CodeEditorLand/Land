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
	assert_eq!(Context::Random_At::Fn(42, 0), Context::Random_At::Fn(42, 0));

	assert_ne!(Context::Random_At::Fn(42, 0), Context::Random_At::Fn(42, 1));

	let mut Ctx = Context::Type::Struct::Anonymous();

	Ctx.Seed = 7;

	let First =
		Context::With::Fn(Ctx.clone(), || Ok(Context::Random::Fn())).expect("draw");

	let Second = Context::With::Fn(Ctx, || Ok(Context::Random::Fn())).expect("draw");

	assert_eq!(First, Second, "same seed, same first draw");

	assert_eq!(First, Context::Random_At::Fn(7, 0));
}
