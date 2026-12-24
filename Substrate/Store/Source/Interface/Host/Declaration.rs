//! # Host::Declaration: host contract, entry and template declarations
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Declaration/Contract.rs"]
pub mod Contract;

#[path = "Declaration/Entry.rs"]
pub mod Entry;

#[path = "Declaration/Template.rs"]
pub mod Template;
