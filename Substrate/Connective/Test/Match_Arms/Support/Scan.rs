//! # Connective::Test::Match_Arms::Support::Scan: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `Scan/`; each leaf owns one
//! fixture.

#[path = "Scan/Tokenize.rs"]
pub mod Tokenize;

#[path = "Scan/WalkRustFiles.rs"]
pub mod WalkRustFiles;

#[path = "Scan/LandRoot.rs"]
pub mod LandRoot;
