//! # Lexeme::Local::Cache: per-thread compiled local tables
//!
//! ## Contract
//!
//! - `LOCAL` maps a local macro name to its compiled, neutralised table for the
//!   current thread.
//!
//! ## Limits
//!
//! - One cache per thread; no cross-thread sharing.

thread_local! {
	pub(super) static LOCAL:RefCell<BBTreeMap<String, Rc<Table>>> =
		RefCell::new(BBTreeMap::new());
}

use std::{cell::RefCell, rc::Rc};

use bbtree::unsync::BBTreeMap;

use Lexical::Pipeline::Table::PipelineTable as Table;
