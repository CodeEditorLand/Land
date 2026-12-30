//! # Hosted::Remap::FoldOrder: the declared order of a group fold
//!
//! ## Contract
//!
//! - `SourceOrder` folds grouped items in the order they were supplied.
//! - `SortedKey` folds grouped items after sorting by source key; it is
//!   meaningful only when keys accompany values (`FoldGrouped`).
//! - `BalancedTree` folds grouped items sorted by source key with a fixed
//!   balanced tree (split at the largest power of two strictly less than `n`).
//!
//! ## Limits
//!
//! - `FoldCanonical` receives values without keys: it never sorts, and treats
//!   both `SourceOrder` and `SortedKey` as left folds in supplied order. Use
//!   `FoldGrouped` (or pre-sorted values) when source-key order is required.
//! - `SourceOrder` and `SortedKey` are left folds; only `BalancedTree` gives
//!   the canonical floating-point depth.

/// The order used to fold a group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FoldOrder {

	/// Fold grouped items in supplied order; `FoldCanonical` uses this order.
	SourceOrder,

	/// Sort grouped items by source key, then fold left; `FoldCanonical` has no
	/// keys and treats this as a left fold in supplied order.
	SortedKey,

	/// Fold grouped items sorted by source key with the canonical balanced
	/// tree; `FoldCanonical` uses supplied value order without sorting.
	BalancedTree,
}
