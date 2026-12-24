//! # Constructive::Requirement::Requirements_Test: unit gates for the requirement declaration

//! Schema index: declares the test leaves under `Requirements_Test/`; each leaf
//! owns one test.

#[path = "Requirements_Test/Repository.rs"]
pub mod Repository;

#[path = "Requirements_Test/Models.rs"]
pub mod Models;

#[path = "Requirements_Test/Store.rs"]
pub mod Store;

#[path = "Requirements_Test/Support.rs"]
pub mod Support;
