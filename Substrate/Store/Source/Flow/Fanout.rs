//! # LibraryStore::Flow::Fanout: the incremental fan-out of one committed write-set
//!
//! ## Contract
//!
//! - `Plan(Store, Table)` MUST map changed tables to the `View` rows reading
//!   them and `Hook` rows attached (`After`); `Last_Written` MUST read the
//!   latest `Commitlog` write set back into table names.
//! - An unknown table MUST yield an empty fan-out; a `Commitlog` row without a
//!   write set MUST yield no tables.
//!
//! ## Limits
//!
//! - `Plan` is the single function answering what reacts to a change; the seed
//!   for a delta stream.
//! - No second fan-out rule.

/// What reacts to a write-set: the changed tables, the views reading them and
/// the hooks attached to them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowFanout {
	pub Table: Vec<String>,

	pub Views: Vec<String>,

	pub Hooks: Vec<String>,
}

#[path = "Fanout/Plan.rs"]
pub mod Plan;

#[path = "Fanout/Last.rs"]
pub mod Last;

#[path = "Fanout/Changes_Of.rs"]
pub mod Changes_Of;

#[path = "Fanout/Table_Of.rs"]
pub mod Table_Of;

#[path = "Fanout/Last_Written.rs"]
pub mod Last_Written;

#[path = "Fanout/Change.rs"]
pub mod Change;

use std::path::Path;
