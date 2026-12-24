//! # Eliminate::Transform::Test::Inlined: categorized test leaves
//!
//! Schema index: declares the test leaves under `Inlined/`; each leaf owns one
//! test.

#[path = "Inlined/Basic.rs"]
pub mod Basic;

#[path = "Inlined/Field.rs"]
pub mod Field;

#[path = "Inlined/Clone.rs"]
pub mod Clone;

#[path = "Inlined/Loop.rs"]
pub mod Loop;

#[path = "Inlined/Container.rs"]
pub mod Container;
