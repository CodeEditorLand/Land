//! # Constructive::Test::Registry::Support: shared fixtures for Registry tests
//!
//! ## Contract
//!
//! - Each leaf owns one helper function, fixture type, constant or
//!   implementation used by the tests in this target.

#[path = "Support/Generated.rs"]
pub mod Generated;

#[path = "Support/BadRender.rs"]
pub mod BadRender;

#[path = "Support/GoodTemplate.rs"]
pub mod GoodTemplate;

#[path = "Support/UnfoldableRender.rs"]
pub mod UnfoldableRender;

#[path = "Support/Toggle.rs"]
pub mod Toggle;

#[path = "Support/AlternatingRender.rs"]
pub mod AlternatingRender;
