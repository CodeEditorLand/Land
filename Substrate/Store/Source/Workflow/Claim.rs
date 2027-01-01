//! # LibraryStore::Workflow::Claim: an Element's request for knowledge, read from the store
//!
//! ## Contract
//!
//! - `Claim` rows MUST be one subscription per `(consumer, producer, kind)`
//!   naming what an Element needs before it can run.
//! - `Poll` and build readiness checks MUST read claims from the store, never
//!   from a JSON file beside the crate.
//! - An absent store MUST be refused by name; a row that does not decode MUST
//!   be reported, never skipped.
//!
//! ## Limits
//!
//! - Claims are facts in the store; the crate's source names only the store and
//!   its own identity.
//! - No alternate claim source.

#[path = "Claim/Key.rs"]
pub mod Key;

#[path = "Claim/Read.rs"]
pub mod Read;

#[path = "Claim/SCHEMA.rs"]
pub mod SCHEMA;

/// One subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowClaim {
	pub Schema: String,

	/// The Element that needs it.
	pub Element: String,

	/// The Element that must produce it.
	pub From: String,

	/// What kind of artefact it needs: `Tree`, `Pages`, `File`, `Sidecar`.
	pub Kind: String,

	/// The variant it needs it for, or empty when any variant will do.
	pub Variant: String,
}

use std::path::Path;

use redb::ReadableDatabase;
use serde::{Deserialize, Serialize};
use Tabular::Storage::Table;
