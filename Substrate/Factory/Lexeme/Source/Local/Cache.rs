//! # Lexeme::Local::Cache: per-thread compiled local tables
//!
//! ## Contract
//!
//! - `LOCAL` maps a local macro name to its compiled, neutralised table for
//!   the current thread.
//!
//! ## Limits
//!
//! - One cache per thread; no cross-thread sharing.

use std::{
	cell::RefCell,
	collections::HashMap,
	rc::Rc,
};

use Lexical::Pipeline::Table::Struct as Table;

thread_local! {
	pub(super) static LOCAL:RefCell<HashMap<String, Rc<Table>>> =
		RefCell::new(HashMap::new());
}
