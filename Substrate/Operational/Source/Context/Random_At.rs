//! # Operational::Context::Random_At: the pure deterministic step
//!
//! ## Contract
//!
//! - `Fn(Seed, Draw) -> u64` MUST be the pure `SplitMix64` step over `Seed`
//!   advanced by `Draw`.
//!
//! ## Limits
//!
//! - Pure arithmetic; no entropy.

/// The pure deterministic step: `SplitMix64` over `Seed` advanced by `Draw`.
pub fn Fn(Seed: u64, Draw: u64) -> u64 {
	let mut X = Seed.wrapping_add(Draw.wrapping_mul(0x9E37_79B9_7F4A_7C15));

	X = (X ^ (X >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);

	X = (X ^ (X >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);

	X ^ (X >> 31)
}
