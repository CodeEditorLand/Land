//! # LibraryStore::Flow::Reducers: the reducer machinery: cascades, connections, fanout, rails, reducers, reductions and rounds
//!
//! Router for the reducer children; each child owns its contract.

#[path = "Cascade.rs"]
pub mod Cascade;

#[path = "Connection.rs"]
pub mod Connection;

#[path = "Fanout.rs"]
pub mod Fanout;

#[path = "Rail.rs"]
pub mod Rail;

#[path = "Reducer.rs"]
pub mod Reducer;

#[path = "Reduction.rs"]
pub mod Reduction;

#[path = "Round.rs"]
pub mod Round;
