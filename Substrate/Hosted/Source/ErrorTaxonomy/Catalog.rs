//! # Hosted::ErrorTaxonomy::Catalog: the message-catalog columns shared with the diagnostic catalog
//!
//! ## Contract
//!
//! - `NLS_Key::Fn` is `error.<code>`; `Telemetry_Event::Fn` maps Warn/Error to
//!   `TelemetryErrorEvent::Const` (`land:{tier}:error`) and Debug/Info to
//!   empty.
//! - `Log_Tag::Fn` maps `mountain.<tag>.<event>` to `<tag>` and every other
//!   code to its first dotted segment.
//!
//! ## Limits
//!
//! - Pure projections; the diagnostic catalog joins these columns with its own
//!   rows.

pub mod Log_Tag;

pub mod NLS_Key;

pub mod TelemetryErrorEvent;

pub mod Telemetry_Event;
