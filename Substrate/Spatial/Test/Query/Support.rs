//! # Spatial::Test::Query::Support: shared fixtures for Query tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/PathItem.rs"]
pub mod PathItem;

#[path = "Support/LinkItem.rs"]
pub mod LinkItem;

#[path = "Support/KeyedItem.rs"]
pub mod KeyedItem;

#[path = "Support/Row.rs"]
pub mod Row;

#[path = "Support/Link.rs"]
pub mod Link;

#[path = "Support/Keyed.rs"]
pub mod Keyed;

#[path = "Support/IDs.rs"]
pub mod IDs;
