//! # Store::Foundation::Vocabulary::Marker::Checkpoint: the `Checkpoint` marker: the desktop main's boot marks already ran
//!
//! ## Contract
//!
//! - `Const`: `land:desktop:CP1:MainProcessService`; the marker this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `Checkpoint` marker: the desktop main's boot marks already ran.
///
/// Used by: Rest (`Rewrite::Shapes::Program::Checkpoint`), the
/// `Checkpoint/*.ts` programs.
pub const Const: &str = "land:desktop:CP1:MainProcessService";
