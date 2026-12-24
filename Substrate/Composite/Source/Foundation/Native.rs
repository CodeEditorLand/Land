//! # Composite::Native: M1 native interfaces: clock, environment and storage
//!
//! ## Contract
//!
//! - `Clock`, `Environment` and `Storage` are host-supplied traits;
//!   `Fixed_Clock` and `Empty_Environment` are deterministic test doubles.
//!
//! ## Limits
//!
//! - Traits only; no host implementation lives here.

pub mod Contract;

pub mod Double;
