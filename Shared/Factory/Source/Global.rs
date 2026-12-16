//! # Factory::Global: the shared lexicon, compiled once
//!
//! ## What this is
//!
//! The global lexicon table: `Definition.rs` holds the `L!` block and this
//! module compiles it once with `Lexicon::Compile` into a `OnceLock`.
//!
//! ## Why it exists
//!
//! Every expansion reads the same folded shapes; compiling the definition
//! block once per process keeps expansion cheap and deterministic.
//!
//! ## What it refuses
//!
//! Nothing at run time: a definition that does not compile panics with the
//! compiler's message (a build/test failure, not a call-site failure).

use std::cell::RefCell;

use Lexicon::Table::Table;

thread_local! {
	static GLOBAL:RefCell<Option<Table>> = const { RefCell::new(None) };
}

/// Compile the shared lexicon from its definition file.
pub fn Compile() -> Table {

	Lexicon::Compile::Fn(include_str!("Definition.rs"))
		.expect("the shared lexicon definition compiles")
}

/// The compiled shared lexicon for this thread.
pub fn Fn() -> Table {

	GLOBAL.with(|Cell| {
		let mut Borrow = Cell.borrow_mut();

		Borrow.get_or_insert_with(Compile).clone()
	})
}
