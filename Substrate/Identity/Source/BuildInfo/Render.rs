//! # Identity::BuildInfo::Render: deterministic projections of one build info record
//!
//! ## Contract
//!
//! - `Schema index`: declares the per-target renderers; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Render` declares the BuildInfo renderers.

pub mod Docs;

pub mod HTML;

pub mod JSON;

pub mod Rust;

pub mod Tauri;

pub mod Telemetry;

pub mod TypeScript;

pub mod Update;
