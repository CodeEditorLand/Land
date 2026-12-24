//! # Eliminate::Test::Integration::Support::TransformSupport: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `TransformSupport/`; each
//! leaf owns one fixture.

#[path = "TransformSupport/Transform.rs"]
pub mod Transform;

#[path = "TransformSupport/TransformWith.rs"]
pub mod TransformWith;

#[path = "TransformSupport/Norm.rs"]
pub mod Norm;

#[path = "TransformSupport/AssertEliminates.rs"]
pub mod AssertEliminates;

#[path = "TransformSupport/AssertUnchanged.rs"]
pub mod AssertUnchanged;
