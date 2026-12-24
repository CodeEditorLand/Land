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

#[path = "ExtHostRPC/Split_Refuses_Embedded_Slash_In_Method.rs"]
pub mod Split_Refuses_Embedded_Slash_In_Method;
