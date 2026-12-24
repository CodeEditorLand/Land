//! # Query: the store's facts, as tracked queries
//!
//! ## Contract
//!
//! - One input MUST carry the rows a caller captured from redb; tracked
//!   functions MUST derive cfg flags and artefact rows from it, memoised
//!   against the capture.
//! - I/O inside a query MUST be refused; a tracked function reads only the
//!   value it was handed.
//! - A durable cache MUST be refused; the graph lives in one process and dies
//!   with it.
//! - A second answer MUST be refused: `Emit::Cfg_Flags_From` stays the one
//!   implementation; the query wraps it.
//!
//! ## Limits
//!
//! - redb is the durable state; the input is rebuilt from it.
//! - No process-external query cache.

#[path = "Query/Artefact.rs"]
pub mod Artefact;

#[path = "Query/Cfg.rs"]
pub mod Cfg;

#[path = "Query/Database.rs"]
pub mod Database;

#[path = "Query/Table.rs"]
pub mod Table;
