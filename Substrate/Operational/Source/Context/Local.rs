//! # Operational::Context::Local: the thread-local context and draw counter
//!
//! ## Contract
//!
//! - `Active` MUST hold the current invocation context; `Draws` MUST hold the
//!   draw counter for the current `With` scope.
//!
//! ## Limits
//!
//! - Thread-local only; no signature change on every reducer.

thread_local! {
	pub(in crate::Context) static Active:RefCell<Option<super::super::Type::OperationalContextRow>> = const { RefCell::new(None) };

	pub(in crate::Context) static Draws:Cell<u64> = const { Cell::new(0) };
}

use std::cell::{Cell, RefCell};
