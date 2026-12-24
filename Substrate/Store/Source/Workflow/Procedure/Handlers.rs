//! # LibraryStore::Workflow::Procedure::Handlers: procedure hook handlers and dispatch
//!
//! Router for the handler children; each child owns its contract.

#[path = "Export_Handlers.rs"]
pub mod Export_Handlers;

#[path = "Infer_Handlers.rs"]
pub mod Infer_Handlers;

#[path = "Substitute_Handlers.rs"]
pub mod Substitute_Handlers;

#[path = "Dispatch.rs"]
pub mod Dispatch;
