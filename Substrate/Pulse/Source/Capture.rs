//! # Pulse::Capture: the record-capture face and its sinks
//!
//! ## Contract
//!
//! - `Fn::Fn(<Word>, <Field>)` MUST push one cleaned entry into the
//!   process-wide ring.
//! - `Drain::Fn()` MUST take every captured entry, oldest first, and leave the
//!   ring empty.
//! - `Trait::PulseCapture` MUST be the sink contract; `Null::CaptureNull` drops
//!   every record and `Ring::CaptureRing` (the canonical
//!   `Container<CaptureRingKind>` row) stores bounded records.
//!
//! ## Limits
//!
//! - The ring is in-process and lossy by capacity; it is not durable storage.
//! - Entries carry `Evidential::Record::Word::Enum::Enum` and fields; the ring
//!   does not invent records.

pub mod Drain;

pub mod Fn;

pub mod Null;

pub mod Ring;

pub mod Trait;
