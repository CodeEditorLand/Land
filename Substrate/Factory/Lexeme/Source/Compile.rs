//! # Lexeme::Compile: compile the shared lexicon once per thread
//!
//! ## Contract
//!
//! - The shared `Factory/Source/Definition.rs` block MUST compile through
//!   `Factory::Global::Compile()` and cache the folded table in a thread-local
//!   `Rc` stripped of invocation spans (`Table::Neutral`).
//! - A definition that does not compile MUST return `Err(String)` and be
//!   rendered by `Error::Fn` as `compile_error!`.
//!
//! ## Limits
//!
//! - `Expand` stamps every template token with call-site span at expansion.
//! - One table per thread; no per-call recompile.

use std::{cell::RefCell, rc::Rc};

use Lexical::Table::Table;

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
