//! # Pulse::Capture::Null: a capture sink that drops every record
//!
//! ## Contract
//!
//! - `CaptureNull` is a unit sink; `ImplCapture` implements `Capture::Trait` and
//!   drops every record.
//!
//! ## Limits
//!
//! - Discards every record; owns no state.

pub mod ImplCapture;

/// A capture sink that drops every record.
pub struct CaptureNull;
