//! # Eliminate::Transform::Analyze::Splice::Support::Await::AwaitFinder: the visitor that notices any await

/// The visitor that notices any `await` in a statement.
pub(in super::super::super) struct AwaitAwaitFinder {
	/// True once an `await` is seen.
	pub(in super::super::super) Found: bool,
}

mod Visit;
