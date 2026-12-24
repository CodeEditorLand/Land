//! # LibraryStore::Interface::Exchange: the exchanged declarations: dialects, exports, proposals and readings
//!
//! Router for the exchange children; each child owns its contract.

#[path = "Dialect.rs"]
pub mod Dialect;

#[path = "Export.rs"]
pub mod Export;

#[path = "Proposal.rs"]
pub mod Proposal;

#[path = "Reading.rs"]
pub mod Reading;
