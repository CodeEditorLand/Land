//! # LibraryStore::Shard::Publish::Group: run publish work that spans several shards in one transaction and seal every touched shard manifest once in the same commit
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Shards>, <Work>)`: run publish work that spans several
//!   shards in one transaction and seal every touched shard manifest once in
//!   the same commit. Joins an active transaction when one exists.
//! - Nested `Publish::Fn`/`Publish::Group` calls join the active transaction
//!   and defer their shard seals to this outermost group; the final seal set is
//!   the union of the listed shards and every nested publish's shard, sorted by
//!   shard order. A failed `Work` or seal drops the transaction so neither rows
//!   nor manifests change.
//!
//! ## Limits
//!
//! - Deferred seals are per-thread; `Work` must run its writes on the thread
//!   that entered the group (the Store single-writer transaction is
//!   thread-local anyway).

/// Run publish work that spans several shards in one transaction and seal
/// every touched shard manifest once in the same commit.
pub fn Fn<T>(
	Store: &Path,

	Shards: &[super::super::Enum::StoreShardEnum],

	Work: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
	if super::super::Publish::In_Group() {
		for Shard in Shards {
			super::super::Publish::Add_Shard(*Shard);
		}

		return crate::Foundation::Family::Txn::Fn(Store, Work);
	}

	let _Previous = super::super::Publish::Enter_Group(Shards);

	let Outcome = crate::Foundation::Family::Txn::Fn(Store, || {
		let Value = Work()?;

		for Shard in super::super::Publish::Take_Group() {
			super::super::Seal::Fn(Store, Shard)?;
		}

		Ok(Value)
	});

	super::super::Publish::Leave_Group();

	Outcome
}

use std::path::Path;
