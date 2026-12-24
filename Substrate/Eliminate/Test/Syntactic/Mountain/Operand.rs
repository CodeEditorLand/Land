//! # Eliminate::Test::Syntactic::Mountain::Operand: categorized test leaves
//!
//! Schema index: declares the test leaves under `Operand/`; each leaf owns one
//! test.

#[path = "Operand/ReceiverOperandWrapped.rs"]
pub mod ReceiverOperandWrapped;

#[path = "Operand/FieldBaseOperandWrapped.rs"]
pub mod FieldBaseOperandWrapped;

#[path = "Operand/IndexOperandWrapped.rs"]
pub mod IndexOperandWrapped;

#[path = "Operand/TryOperandWrapped.rs"]
pub mod TryOperandWrapped;

#[path = "Operand/CastOperandWrapped.rs"]
pub mod CastOperandWrapped;

#[path = "Operand/ReferenceOperandWrapped.rs"]
pub mod ReferenceOperandWrapped;

#[path = "Operand/ReferenceBinaryOperandWrapped.rs"]
pub mod ReferenceBinaryOperandWrapped;
