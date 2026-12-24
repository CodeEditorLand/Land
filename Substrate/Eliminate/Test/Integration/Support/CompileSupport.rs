//! # Eliminate::Test::Integration::Support::CompileSupport: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `CompileSupport/`; each leaf
//! owns one fixture.

#[path = "CompileSupport/ScratchDir.rs"]
pub mod ScratchDir;

#[path = "CompileSupport/Compile.rs"]
pub mod Compile;

#[path = "CompileSupport/AssertEliminatesAndCompiles.rs"]
pub mod AssertEliminatesAndCompiles;

#[path = "CompileSupport/AssertUnchangedAndCompiles.rs"]
pub mod AssertUnchangedAndCompiles;
