//! # Store::Foundation::Vocabulary::IPC::Local_Transcription::Stop: wire method `localTranscription:stop`
//!
//! ## Contract
//!
//! - `Const`: `localTranscription:stop`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localTranscription:stop`.
///
/// Used by: Mountain (`WindServiceHandlers/LocalTranscription/Stop.rs`),
/// Wind (`localTranscription`).
pub const Const: &str = "localTranscription:stop";
