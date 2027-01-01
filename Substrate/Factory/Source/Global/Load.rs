//! # Factory::Global::Load: cached shared lexicon
//!
//! ## Contract
//!
//! - `Fn() -> Result<Rc<Table>, String>`: the compiled shared lexicon for this
//!   thread, compiling it on first use.
//! - The table is shared behind an `Rc`, so each expansion borrows it instead
//!   of cloning every atom and shape.
//!
//! ## Limits
//!
//! - One cache entry per thread; `Clear::Fn` drops it.

/// The compiled shared lexicon for this thread, compiling it on first use.
///
/// The table is shared behind an `Rc`, so each expansion borrows it instead of
/// cloning every atom and shape.
pub fn Fn() -> Result<Rc<Table>, String> {

	super::Cache::GLOBAL.with(|Cell| {
		let mut Borrow = Cell.borrow_mut();

		if let Some(Table) = Borrow.as_ref() {
			return Ok(Rc::clone(Table));
		}

		let Table = Rc::new(super::Compile::Fn()?);

		*Borrow = Some(Rc::clone(&Table));

		Ok(Table)
	})
}

use std::rc::Rc;

use Lexical::Pipeline::Table::PipelineTable as Table;
