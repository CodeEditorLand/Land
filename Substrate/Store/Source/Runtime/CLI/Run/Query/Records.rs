//! # CLI::Run::Query::Records: the record readers: changes, channels, columns, composition, concepts and consumers
//!
//! Router for the record children; each child owns its contract.

#[path = "Changes.rs"]
pub mod Changes;

#[path = "Channels.rs"]
pub mod Channels;

#[path = "Columns.rs"]
pub mod Columns;

#[path = "Composition.rs"]
pub mod Composition;

#[path = "Concepts.rs"]
pub mod Concepts;

#[path = "Consumer_Show.rs"]
pub mod Consumer_Show;

#[path = "Consumers.rs"]
pub mod Consumers;
