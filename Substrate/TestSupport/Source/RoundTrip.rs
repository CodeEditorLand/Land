//! # TestSupport::RoundTrip: serde round-trip guards
//!
//! ## Contract
//!
//! - Declares `Json` (serialize to a value), `Text` (serialize to stable
//!   text) and `Legacy` (legacy-spelling acceptance).
//!
//! ## Limits
//!
//! - Values must implement `Serialize + DeserializeOwned`; equality is
//!   checked through canonical JSON so DTOs do not need `PartialEq`.

pub mod Json;

pub mod Legacy;

pub mod Text;
