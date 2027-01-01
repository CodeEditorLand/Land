//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Before: the visitor that notices an effect before the read

/// The visitor that notices an effectful expression before the read.
pub(in super::super::super) struct EffectBefore {
	/// True once an effectful expression ending before the read is seen.
	pub(in super::super::super) Found: bool,

	/// Line and column the read begins at.
	pub(in super::super::super) Read: (usize, usize),
}

mod Visit;
