//! # Lexeme::Compile::Fn: compile the shared lexicon once per thread
//!
//! ## Contract
//!
//! - `Fn() -> Result<Rc<Table>, String>`: the shared lexicon table for this
//!   thread, compiled on first use and cached.

/// The shared lexicon table for this thread, compiled on first use.
pub(crate) fn Fn() -> Result<Rc<Table>, String> {
	SHARED.with(|Cell| {
		if let Some(Table) = Cell.borrow().as_ref() {
			return Ok(Rc::clone(Table));
		}

		let Table = Rc::new(Factory::Global::Compile::Fn()?.Neutral());

		*Cell.borrow_mut() = Some(Rc::clone(&Table));

		Ok(Table)
	})
}

use std::rc::Rc;

use Lexical::Pipeline::Table::PipelineTable as Table;

use super::Cache::SHARED;
