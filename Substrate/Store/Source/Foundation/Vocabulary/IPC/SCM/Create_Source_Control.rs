//! # Store::Foundation::Vocabulary::IPC::SCM::Create_Source_Control: wire method `scm:createSourceControl`
//!
//! ## Contract
//!
//! - `Const`: `scm:createSourceControl`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `scm:createSourceControl`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`scm`).
pub const Const: &str = "scm:createSourceControl";
