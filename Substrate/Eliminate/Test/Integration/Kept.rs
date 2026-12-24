//! # Eliminate::Test::Integration::Kept: categorized integration test leaves
//!
//! Schema index: declares the integration test leaves under `Kept/`; each leaf
//! owns one test.

#[path = "Kept/MultiUseKept.rs"]
mod MultiUseKept;

#[path = "Kept/Idempotent.rs"]
mod Idempotent;
