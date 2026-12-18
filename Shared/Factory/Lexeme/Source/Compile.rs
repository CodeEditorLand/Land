//! # FactoryMacro::Compile: compile the shared lexicon once per thread
//!
//! ## What this is
//!
//! Compiles the shared `Factory/Source/Definition.rs` block through
//! `Factory::Global::Compile()` and caches the folded table in a thread-local
//! `Rc`, stripped of invocation spans (`Table::Neutral`).
//!
//! ## Why it exists
//!
//! Every `T!`, `reference!` and `Local!` call needs the same folded table.
//! Compiling the `L!` block from source on every invocation made the whole
//! Element fleet pay the parse + fold cost per macro call. Caching the table
//! with call-site spans keeps it valid across invocations (the rustc
//! use-after-free ICE came from spans owned by an earlier invocation), and
//! `Expand` stamps every template token with the call-site span at expansion.
//!
//! ## What it refuses
//!
//! A definition that does not compile is returned as `Err(String)` and
//! rendered by `Error::Fn` as `compile_error!`.

use std::{cell::RefCell, rc::Rc};

use Lexicon::Table::Table;

thread_local! {
	static SHARED:RefCell<Option<Rc<Table>>> = const { RefCell::new(None) };
}

/// The shared lexicon table for this thread, compiled on first use.
pub(crate) fn Fn() -> Result<Rc<Table>, String> {
	SHARED.with(|Cell| {
		if let Some(Table) = Cell.borrow().as_ref() {
			return Ok(Rc::clone(Table));
		}

		let Table = Rc::new(Factory::Global::Compile()?.Neutral());

		*Cell.borrow_mut() = Some(Rc::clone(&Table));

		Ok(Table)
	})
}
