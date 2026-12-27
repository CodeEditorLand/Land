//! # Hosted::Poison: recover state from poisoned standard locks
//!
//! ## Contract
//!
//! - `Recover::Fn(<Poisoned>) -> T`: returns the guard carried by a
//!   `std::sync::PoisonError` so a panic in one lock holder does not turn every
//!   later acquisition into a second panic.
//!
//! ## Limits
//!
//! - Recovered state may reflect a write interrupted by a panic; callers whose
//!   invariant cannot tolerate partial state must validate after recovery or
//!   keep propagating the poison error.
//!
//! Because: the panic that poisoned a mutex or rwlock already unwound; treating
//! the poison flag as fatal converts one fault into a cascading outage.

pub mod Recover;
