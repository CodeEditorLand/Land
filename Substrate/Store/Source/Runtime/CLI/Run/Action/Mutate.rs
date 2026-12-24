//! # CLI::Run::Action::Mutate: mutate the store
//!
//! Router for the write verb children; each child owns its contract.

#[path = "Advance.rs"]
pub mod Advance;

#[path = "Machine.rs"]
pub mod Machine;

#[path = "Project.rs"]
pub mod Project;

#[path = "Publish.rs"]
pub mod Publish;
