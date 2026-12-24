//! # LibraryStore::Build::Check::Run::Family::Reducers: connection and reducer-graph checks
//!
//! Router for the reducer children; each child owns its contract.

#[path = "Connection.rs"]
pub mod Connection;

#[path = "Every_Reducer_Has_A_Dispatcher.rs"]
pub mod Every_Reducer_Has_A_Dispatcher;

#[path = "Every_Reducer_Is_Isolated.rs"]
pub mod Every_Reducer_Is_Isolated;

#[path = "Reducer_Acyclic.rs"]
pub mod Reducer_Acyclic;

#[path = "Reducer_Consistent.rs"]
pub mod Reducer_Consistent;
