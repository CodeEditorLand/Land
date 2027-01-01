//! # Eliminate::Transform::Analyze::Splice::Support::Await::AwaitCheck: the visitor that notices an unrelated await

/// The visitor that notices an `await` whose base excludes the read.
pub(in super::super::super) struct AwaitAwaitCheck {
	/// True once such an `await` is seen.
	pub(in super::super::super) Found: bool,

	/// Start and end line/column of the read.
	pub(in super::super::super) Read: ((usize, usize), (usize, usize)),
}

mod Visit;
