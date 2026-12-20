//! # Factory::Global: the shared lexicon, compiled once
//!
//! ## Contract
//!
//! - `Definition.rs` MUST hold the `L!` block; this module MUST compile it once
//!   with `Lexical::Compile` into a thread-local cache.
//! - A definition that does not compile MUST return `Err(String)`; the
//!   proc-macro face renders it as `compile_error!`; no `.expect` in the
//!   engine.
//!
//! ## Limits
//!
//! - One folded shape table per process.
//! - Deterministic and cheap expansion.

use std::{cell::RefCell, rc::Rc};

use Lexical::Table::Table;

thread_local! {
	static GLOBAL:RefCell<Option<Rc<Table>>> = const { RefCell::new(None) };
}

/// Compile the shared lexicon from its definition file.
pub fn Compile() -> Result<Table, String> {

	Lexical::Compile::Fn(include_str!("Definition.rs"))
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
