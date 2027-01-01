//! # LibraryStore::Foundation::Discard::Ack: a typed intentional null acknowledgement
//!
//! ## Limits
//!
//! - The handler accepted the call and has no value to return.

/// A typed intentional null acknowledgement.
///
/// The handler accepted the call and has no value to return; the reason is
/// carried by the call site so a scan can distinguish it from a swallowed
/// failure.
pub fn Fn(_Reason: Reason) -> Result<Value, String> { Ok(Value::Null) }

use serde_json::Value;

use super::Reason::DiscardReasonRow as Reason;
