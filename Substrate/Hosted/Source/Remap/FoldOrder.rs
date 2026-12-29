//! # Hosted::Remap::FoldOrder: the declared order of a group fold
//!
//! ## Contract
//!
//! - `SourceOrder` folds values in the order the grouped items were supplied.
//! - `SortedKey` folds after sorting items by source key.
//! - `BalancedTree` folds sorted source-key values with a fixed balanced tree
//!   (split at the largest power of two strictly less than `n`).
//!
//! ## Limits
//!
//! - `SourceOrder` and `SortedKey` are left folds; only `BalancedTree` gives
//!   the canonical floating-point depth.

/// The order used to fold a group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FoldOrder {
	/// Fold in the order items were supplied.
	SourceOrder,

	/// Sort by source key, then fold left.
	SortedKey,

	/// Fold sorted source-key values with the canonical balanced tree.
	BalancedTree,
}
