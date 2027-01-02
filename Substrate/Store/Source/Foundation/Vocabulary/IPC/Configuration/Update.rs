//! # Store::Foundation::Vocabulary::IPC::Configuration::Update: wire method `configuration:update`
//!
//! ## Contract
//!
//! - `Const`: `configuration:update`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:update`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:update";
