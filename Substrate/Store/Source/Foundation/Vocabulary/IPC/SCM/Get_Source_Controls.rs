//! # Store::Foundation::Vocabulary::IPC::SCM::Get_Source_Controls: wire method `scm:getSourceControls`
//!
//! ## Contract
//!
//! - `Const`: `scm:getSourceControls`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `scm:getSourceControls`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`scm`).
pub const Const: &str = "scm:getSourceControls";
