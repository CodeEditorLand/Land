//! # Store::Foundation::Vocabulary::IPC::Local_Transcription::Start: wire method `localTranscription:start`
//!
//! ## Contract
//!
//! - `Const`: `localTranscription:start`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localTranscription:start`.
///
/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Start.rs`),
/// Wind (`localTranscription`).
pub const Const: &str = "localTranscription:start";
