//! # Eliminate::Test::Integration::Control: categorized integration test leaves
//!
//! Schema index: declares the integration test leaves under `Control/`; each
//! leaf owns one test.

#[path = "Control/BlockIntoIfLet.rs"]
mod BlockIntoIfLet;

#[path = "Control/IfGuard.rs"]
mod IfGuard;

#[path = "Control/LoopURI.rs"]
mod LoopURI;

#[path = "Control/MatchScrutinee.rs"]
mod MatchScrutinee;

#[path = "Control/NegatedBool.rs"]
mod NegatedBool;

#[path = "Control/TypeAnnotation.rs"]
mod TypeAnnotation;
