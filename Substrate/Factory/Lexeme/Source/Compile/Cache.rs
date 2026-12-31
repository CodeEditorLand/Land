//! # Lexeme::Compile::Cache: per-thread shared table
//!
//! ## Contract
//!
//! - `SHARED` caches the compiled shared lexicon table for the current thread.

thread_local! {
	pub(super) static SHARED:RefCell<Option<Rc<Table>>> = const { RefCell::new(None) };
}

use std::{cell::RefCell, rc::Rc};

use Lexical::Pipeline::Table::PipelineTable as Table;
