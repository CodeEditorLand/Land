//! # Identity::BuildInfo: one typed build version metadata record and its projections
//!
//! ## Contract
//!
//! - `Model::Struct`: the typed build version metadata record: schema, product,
//!   product version, channel, commit, build date, build kind, platform and
//!   feature set.
//! - `Input::Struct`: the raw values a caller collects before normalization.
//! - `Collect::Fn`: normalize and validate one `Input::Struct` into one
//!   `Model::Struct`; empty required fields are refused, features are trimmed,
//!   sorted and deduplicated, and absent optional fields take their declared
//!   defaults (`unknown` build date, `product` build kind, host platform).
//! - `Render::{Rust, TypeScript, JSON, Tauri, HTML, Telemetry, Update,
//!   Docs}::Fn`: deterministic projections of one `Model::Struct`; the same
//!   record always renders the same bytes.
//! - `MUST` stay deterministic: no wall clock, no locale, no environment read
//!   in a renderer (mechanism: renderers take only `&Struct`).
//! - `MUST NOT` be a second product identity: product name, version, channel
//!   and commit are supplied by the caller from the product document; this
//!   owner adds the build facts and owns the projection shapes.
//!
//! ## Limits
//!
//! - Does not read `product.json`, `.env.Land*` or the filesystem; the build
//!   side (`Maintain Codegen Identity`) and package emitters collect inputs.
//! - Does not write files; callers hand the rendered text to their own write
//!   stage.
//!
//! Because: product version, channel, commit, build date, build kind, platform
//! and feature set were copied into separate Rust, TypeScript, Tauri, HTML,
//! telemetry, update and documentation sites; one typed record with one
//! renderer per target lets every consumer read the same projection.

pub mod Collect;

pub mod Input;

pub mod Model;

pub mod Render;

#[cfg(test)]
pub mod Tests;

pub use Model::BuildInfoModelRow;
