//! # Eliminate::Transform::Analyze::Safe::Tests: the size, purity and liveness predicates

//! Schema index: declares the test leaves under `Tests/`; each leaf owns one
//! test.

#[path = "Tests/Safety.rs"]
pub mod Safety;

#[path = "Tests/Count.rs"]
pub mod Count;

#[path = "Tests/Liveness.rs"]
pub mod Liveness;

#[path = "Tests/Support.rs"]
pub mod Support;
