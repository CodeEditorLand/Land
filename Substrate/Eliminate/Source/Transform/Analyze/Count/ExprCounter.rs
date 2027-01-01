//! # Eliminate::Transform::Analyze::Count::ExprCounter: the visitor that counts one identifier

/// The visitor that counts one identifier.
pub(super) struct CountExprCounter<'a> {
	/// The identifier name being counted.
	pub(super) Target: &'a str,

	/// How many reads have been seen so far.
	pub(super) Count: usize,

	/// True when a read of the target sits inside a closure body.
	pub(super) InClosure: bool,

	/// True when a read of the target sits inside a loop body.
	pub(super) InLoop: bool,

	/// True when a read of the target sits inside a `move` closure or an
	/// `async` block that captures it.
	pub(super) InMove: bool,

	/// True while the visitor is descending inside a loop body.
	pub(super) InsideLoop: bool,
}

mod Visit;
