//! # Store::Foundation::Vocabulary::IPC::Local_Transcription::Get_Model_Status: wire method `localTranscription:getModelStatus`
//!
//! ## Contract
//!
//! - `Const`: `localTranscription:getModelStatus`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localTranscription:getModelStatus`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/LocalTranscription/GetModelStatus.rs`), Wind
/// (`localTranscription`).
pub const Const: &str = "localTranscription:getModelStatus";
