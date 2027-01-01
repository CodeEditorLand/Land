//! # LibraryStore::Shard::Publish: one shard's writes and seal in one transaction
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Shard>, <Work>) -> Result<T, String>` runs `Work` inside one
//!   `Foundation::Family::Txn` and seals the shard manifest in the same commit;
//!   a failed `Work` drops the transaction so neither rows nor manifest change.
//! - A nested call joins the active transaction instead of opening a second
//!   writer. Inside an enclosing `Publish::Group` the nested shard seal is
//!   deferred to that group's single seal pass, so a batched publish hashes and
//!   seals each touched shard once in the same transaction.
//! - Unchanged tables are skipped by the family writers' digest check and an
//!   unchanged manifest is skipped by `Seal`, so an unchanged shard commit
//!   writes no row.
//!
//! ## Limits
//!
//! - The closure is opaque: shard membership is enforced by the caller's choice
//!   of `Shard` and checked by `Verify`; a write to a table of another shard
//!   inside `Work` is not refused at runtime.

/// Run one shard's publish work and seal its manifest in the same transaction.
pub fn Fn<T>(
	Store:&Path,

	Shard:super::Enum::StoreShardEnum,

	Work:impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {

	if In_Group() {
		Add_Shard(Shard);

		return crate::Foundation::Family::Txn::Fn(Store, Work);
	}

	crate::Foundation::Family::Txn::Fn(Store, || {
		let Value = Work()?;

		super::Seal::Fn(Store, Shard)?;

		Ok(Value)
	})
}

/// Whether a `Publish::Group` is collecting deferred seals on this thread.
pub(super) fn In_Group() -> bool {

	Deferred.with(|Cell| Cell.borrow().is_some())
}

/// Add one shard to the enclosing group's deferred seal set.
pub(super) fn Add_Shard(Shard:super::Enum::StoreShardEnum) {

	Deferred.with(|Cell| {
		if let Some(Set) = Cell.borrow_mut().as_mut() {
			Set.insert(Shard);
		}
	});
}

/// Enter a group seal scope with the listed shards; returns the previous
/// scope (always `None` for the outermost group).
pub(super) fn Enter_Group(
	Shards:&[super::Enum::StoreShardEnum],
) -> Option<bbtree::unsync::BBTreeSet<super::Enum::StoreShardEnum>> {

	let Set:bbtree::unsync::BBTreeSet<super::Enum::StoreShardEnum> =
		Shards.iter().copied().collect();

	Deferred.with(|Cell| Cell.borrow_mut().replace(Set))
}

/// Every shard the group must seal: the listed shards plus nested publishes.
pub(super) fn Take_Group() -> bbtree::unsync::BBTreeSet<super::Enum::StoreShardEnum> {

	Deferred.with(|Cell| Cell.borrow().clone().unwrap_or_default())
}

/// Leave the outermost group seal scope.
pub(super) fn Leave_Group() {

	Deferred.with(|Cell| *Cell.borrow_mut() = None);
}

pub mod Group;

thread_local! {
	static Deferred:RefCell<
		Option<bbtree::unsync::BBTreeSet<super::Enum::StoreShardEnum>>,

	> = const { RefCell::new(None) };
}

use std::cell::RefCell;

use std::path::Path;
