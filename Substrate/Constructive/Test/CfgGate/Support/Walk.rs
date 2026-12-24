//! # Constructive::Test::CfgGate::Support::Walk: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `Walk/`; each leaf owns one
//! fixture.

#[path = "Walk/LandRoot.rs"]
pub mod LandRoot;

#[path = "Walk/ProductFiles.rs"]
pub mod ProductFiles;

#[path = "Walk/AllProductFiles.rs"]
pub mod AllProductFiles;

#[path = "Walk/StripComment.rs"]
pub mod StripComment;

#[path = "Walk/Relative.rs"]
pub mod Relative;

#[path = "Walk/QuotedAfter.rs"]
pub mod QuotedAfter;

#[path = "Walk/Declarations.rs"]
pub mod Declarations;

#[path = "Walk/RailPaths.rs"]
pub mod RailPaths;
