//! # Store::Foundation::Vocabulary::IPC::Local_Transcription::Push_Audio: wire method `localTranscription:pushAudio`
//!
//! ## Contract
//!
//! - `Const`: `localTranscription:pushAudio`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localTranscription:pushAudio`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/LocalTranscription/PushAudio.rs`),
/// Wind (`localTranscription`).
pub const Const: &str = "localTranscription:pushAudio";
