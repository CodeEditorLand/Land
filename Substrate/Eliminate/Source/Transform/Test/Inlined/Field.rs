//! # Eliminate::Transform::Test::Inlined::Field: categorized test leaves
//!
//! Schema index: declares the test leaves under `Field/`; each leaf owns one
//! test.

#[path = "Field/FieldCrossesEffectfulStatement.rs"]
pub mod FieldCrossesEffectfulStatement;

#[path = "Field/FieldCrossesPureMethodStatement.rs"]
pub mod FieldCrossesPureMethodStatement;
