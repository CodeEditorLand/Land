//! # Constructive::Emit::Cfg: cfg-flag and route-registration emitters
//!
//! ## Contract
//!
//! - `Emit_Cfg_Flags::Fn` emits cfg flags from the store's rails and
//!   subscriptions.
//! - `Emit_Route_Registration::Fn` emits route registration from the stored
//!   route rows and active rails.

pub mod Emit_Cfg_Flags;

pub mod Emit_Route_Registration;
