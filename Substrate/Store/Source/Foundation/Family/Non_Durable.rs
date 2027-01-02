//! # LibraryStore::Foundation::Family::Non_Durable: whether the operator opted into non-durable commits through `LAND_STORE_DURABILITY=none`; read once per process, default `false`

/// Whether the operator opted into non-durable commits through
/// `LAND_STORE_DURABILITY=none`; read once per process, default `false`
/// (`Durability::Immediate`, the durable default).
///
/// A non-durable commit skips the fsync per commit, but it exists only in
/// this process's memory until a later durable commit: a crash or power loss
/// can lose it and leave `Knowledge.redb` at its previous commit. The store is
/// regenerable, so that trade-off is opt-in for build pipelines, never the
/// default.
pub(super) fn Fn() -> bool {
	static Opt_In: OnceLock<bool> = OnceLock::new();

	*Opt_In.get_or_init(|| {
		Hosted::Environment::Read::String(
			Hosted::Environment::Typed::LAND_STORE_DURABILITY,
		)
		.map(|Value| Value.eq_ignore_ascii_case("none"))
		.unwrap_or(false)
	})
}

use super::*;
