//! # Pulse::Record::Entry: one captured record on the canonical Evidential row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Evidential::Record::Row` Container row: the
//!   closed word and ordered fields; construction, validation and rendering are
//!   owned by `Evidential::Record::Row` and `Evidential::Record`.
//!
//! ## Limits
//!
//! - Type alias only; no parallel word, field list, joiner or renderer.

/// One captured record: the canonical printed-record Container row.
pub type Struct = Evidential::Record::Row::Row;
