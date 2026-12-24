//! # Kernel::Test::Support::Recursor: recursor fixtures
//!
//! ## Contract
//!
//! - `Double`: doubles a `u32` fact; `Refuse`: refuses a `u32` fact with its
//!   value in the message.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Double;

pub mod Refuse;
