//! # Store::Foundation::Vocabulary::IPC::Local_Transcription::Cancel: wire method `localTranscription:cancel`
//!
//! ## Contract
//!
//! - `Const`: `localTranscription:cancel`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localTranscription:cancel`.
///
/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Cancel.rs`),
/// Wind (`localTranscription`).
pub const Const: &str = "localTranscription:cancel";
