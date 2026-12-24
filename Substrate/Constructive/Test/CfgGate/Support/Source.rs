//! # Constructive::Test::CfgGate::Support::Source: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `Source/`; each leaf owns one
//! fixture.

#[path = "Source/SkipDirs.rs"]
pub mod SkipDirs;

#[path = "Source/DeclarationsPath.rs"]
pub mod DeclarationsPath;

#[path = "Source/ExpectedDeclarations.rs"]
pub mod ExpectedDeclarations;
