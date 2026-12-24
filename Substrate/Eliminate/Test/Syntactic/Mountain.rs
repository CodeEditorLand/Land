//! # Eliminate::Test::Syntactic::Mountain: categorized test leaves
//!
//! Schema index: declares the test leaves under `Mountain/`; each leaf owns one
//! test.

#[path = "Mountain/Macro.rs"]
pub mod Macro;

#[path = "Mountain/Field.rs"]
pub mod Field;

#[path = "Mountain/Await.rs"]
pub mod Await;

#[path = "Mountain/Operand.rs"]
pub mod Operand;

#[path = "Mountain/Cast.rs"]
pub mod Cast;

#[path = "Mountain/Binding.rs"]
pub mod Binding;
