//! # LibraryStore::Foundation::Discard::Ack_With: a typed null ack for a caller-chosen error type
//!
//! ## Limits
//!
//! - `E` is never constructed.

/// A typed intentional null acknowledgement for a handler whose error type is
/// not `String`.
///
/// Same contract as `Ack::Fn` with the error type chosen by the caller (for
/// example `Error_Common::Enum`); `E` is never constructed.
pub fn Fn<E>(_Reason: Reason) -> Result<Value, E> { Ok(Value::Null) }

use serde_json::Value;

use super::Reason::DiscardReasonRow as Reason;
