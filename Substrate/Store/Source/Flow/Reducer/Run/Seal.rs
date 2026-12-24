//! # Reducer::Run::Seal: seal, freeze, lock and cascade passes
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Cascade_Run;

pub mod Freeze_Derive;

pub mod Freeze_Run;

pub mod Lock_Verify;

pub mod Lock_Write;
