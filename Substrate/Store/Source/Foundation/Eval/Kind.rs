//! # Eval::Kind: evaluate one key kind
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Kind/Check.rs"]
pub mod Check;

#[path = "Kind/Element.rs"]
pub mod Element;

#[path = "Kind/Flag.rs"]
pub mod Flag;

#[path = "Kind/Reducer.rs"]
pub mod Reducer;

#[path = "Kind/Requirement.rs"]
pub mod Requirement;
