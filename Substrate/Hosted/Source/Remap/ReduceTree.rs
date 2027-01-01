//! # Hosted::Remap::ReduceTree: canonical balanced binary reduction
//!
//! ## Contract
//!
//! - Empty input returns `None`; one value returns that value.
//! - `n > 1` splits at the largest power of two strictly less than `n`, reduces
//!   both halves recursively, and combines the two results.
//! - Depth is `ceil(log2 n)`; this is the canonical floating-point order.
//!
//! ## Limits
//!
//! - The tree uses O(n) stack frames only along the logarithmic depth; it
//!   allocates the split vector at each internal node.

/// Reduces values with the canonical balanced tree.
pub fn Fn<V, C>(Values: Vec<V>, Combine: &C) -> Option<V>
where
	C: Combine<Value = V>, {
	Reduce(Values, Combine)
}

fn Reduce<V, C>(Values: Vec<V>, Combine: &C) -> Option<V>
where
	C: Combine<Value = V>, {
	if Values.is_empty() {
		return None;
	}

	if Values.len() == 1 {
		return Values.into_iter().next();
	}

	let Split = Largest_Power_Of_Two_Less_Than(Values.len());

	let mut Left = Values;

	let Right = Left.split_off(Split);

	let Left_Value = Reduce(Left, Combine)?;

	let Right_Value = Reduce(Right, Combine)?;

	Some(Combine.Combine(Left_Value, Right_Value))
}

fn Largest_Power_Of_Two_Less_Than(Count: usize) -> usize {
	let mut Split = 1usize;

	while Split.saturating_mul(2) < Count {
		Split = Split.saturating_mul(2);
	}

	Split
}

use super::Combine::Combine;
