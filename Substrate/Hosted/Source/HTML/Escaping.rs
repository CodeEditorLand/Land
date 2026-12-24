//! # Hosted::HTML::Escaping: HTML prose escaping
//!
//! Router for the escaping children; each child owns its contract.

#[path = "Escape.rs"]
pub mod Escape;

#[path = "EntityAt.rs"]
pub(super) mod EntityAt;
