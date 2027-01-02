//! # Store::Foundation::Vocabulary::IPC::Editor::Reveal_Range: wire method `editor:revealRange`
//!
//! ## Contract
//!
//! - `Const`: `editor:revealRange`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `editor:revealRange`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`editor`).
pub const Const: &str = "editor:revealRange";
