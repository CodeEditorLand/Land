//! # LibraryStore::Flow::Reducer::Run: dispatch one reducer by id
//!
//! ## Contract
//!
//! - `Fn(<Store>, <ID>) -> Result<String, String>`: pushes `ID` on the running
//!   stack, runs `Inner::Fn` inside one transaction and pops the id.
//! - `Inner::Fn` MUST route each declared Store reducer id to its leaf
//!   `Fn(Store)` arm, then to a registered Element handler (`External_For`),
//!   and MUST refuse a registered-but-unimplemented reducer and an unknown id
//!   by name.
//! - `MUST` run every reducer arm in one transaction: a failure (including a
//!   hook's) rolls the whole reducer back.
//!
//! ## Limits
//!
//! - Each reducer arm lives in its own leaf module; this file only dispatches.
//! - The dispatcher check
//!   (`Check::Run::Family::Every_Reducer_Has_A_Dispatcher`) scans
//!   `Run/Inner.rs` for the `"ID" =>` arms.

#[path = "Run/Derive.rs"]
pub mod Derive;

#[path = "Run/Reduce.rs"]
pub mod Reduce;

#[path = "Run/Seal.rs"]
pub mod Seal;

#[path = "Run/Inner.rs"]
pub mod Inner;

/// Dispatch one reducer by id, tracking the running stack.
pub fn Fn(Store: &Path, ID: &str) -> Result<String, String> {
	super::Running.with(|Cell| Cell.borrow_mut().push(ID.to_string()));

	let Outcome = Inner::Fn(Store, ID);

	super::Running.with(|Cell| {
		Cell.borrow_mut().pop();
	});

	Outcome
}

use std::path::Path;
