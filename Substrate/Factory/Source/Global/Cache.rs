//! # Factory::Global::Cache: the thread-local lexicon cache
//!
//! ## Contract
//!
//! - `GLOBAL`: one folded shape table per thread.
//!
//! ## Limits
//!
//! - Access is module-private to `Global`.

use std::{cell::RefCell, rc::Rc};

use Lexical::Pipeline::Table::Struct as Table;

thread_local! {
	pub(super) static GLOBAL:RefCell<Option<Rc<Table>>> = const { RefCell::new(None) };
}
