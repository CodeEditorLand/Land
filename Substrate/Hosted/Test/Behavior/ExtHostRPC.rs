//! # Hosted::Test::Behavior::ExtHostRPC: surface split regression
//!
//! ## Contract
//!
//! - `Split_Refuses_Embedded_Slash_In_Method`: `ExtHostRPC::Split` MUST refuse
//!   a method segment containing `/`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Split_Refuses_Embedded_Slash_In_Method;
