//! # Eval::Value: evaluate derived, declared and other keys
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Value/Declared.rs"]
pub mod Declared;

#[path = "Value/Derived.rs"]
pub mod Derived;

#[path = "Value/Other.rs"]
pub mod Other;
