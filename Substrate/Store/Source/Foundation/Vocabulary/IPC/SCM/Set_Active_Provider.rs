//! # Store::Foundation::Vocabulary::IPC::SCM::Set_Active_Provider: wire method `scm:setActiveProvider`
//!
//! ## Contract
//!
//! - `Const`: `scm:setActiveProvider`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `scm:setActiveProvider`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`scm`).
pub const Const: &str = "scm:setActiveProvider";
