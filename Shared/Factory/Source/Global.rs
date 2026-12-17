//! # Factory::Global: the shared lexicon, compiled once
//!
//! ## What this is
//!
//! The global lexicon table: `Definition.rs` holds the `L!` block and this
//! module compiles it once with `Lexicon::Compile` into a thread-local cache.
//!
//! ## Why it exists
//!
//! Every expansion reads the same folded shapes; compiling the definition
//! block once per process keeps expansion cheap and deterministic.
//!
//! ## What it refuses
//!
//! A definition that does not compile is returned as `Err(String)` with the
//! compiler's message. The proc-macro face renders that refusal as
//! `compile_error!`; no `.expect` sits in the engine.

use std::{cell::RefCell, rc::Rc};

use Lexicon::Table::Table;

thread_local! {
	static GLOBAL:RefCell<Option<Rc<Table>>> = const { RefCell::new(None) };
}

/// Compile the shared lexicon from its definition file.
pub fn Compile() -> Result<Table, String> {
	Lexicon::Compile::Fn(include_str!("Definition.rs"))
}

/// The compiled shared lexicon for this thread, compiling it on first use.
///
/// The table is shared behind an `Rc`, so each expansion borrows it instead of
/// cloning every atom and shape.
pub fn Fn() -> Result<Rc<Table>, String> {
	GLOBAL.with(|Cell| {
		let mut Borrow = Cell.borrow_mut();

		if let Some(Table) = Borrow.as_ref() {
			return Ok(Rc::clone(Table));
		}

		let Table = Rc::new(Compile()?);

		*Borrow = Some(Rc::clone(&Table));

		Ok(Table)
	})
}

/// Drop this thread's cached table so the next `Fn` compiles it again.
pub fn Clear() { GLOBAL.with(|Cell| *Cell.borrow_mut() = None); }
