//! # Factory::Test::Library::Refusal: unknown shape and wrong arity refusals
//!
//! ## Contract
//!
//! - An unknown shape MUST be refused by name and a wrong arity MUST name the
//!   expected argument count.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Refusal/Unknown_Shape_Is_Refused_By_Name.rs"]
pub mod Unknown_Shape_Is_Refused_By_Name;

#[path = "Refusal/Wrong_Arity_Is_Refused.rs"]
pub mod Wrong_Arity_Is_Refused;
