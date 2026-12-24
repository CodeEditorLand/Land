//! # Projective::Test::Render: projection rendering, tables and markdown cells
//!
//! ## Contract
//!
//! - `Render` MUST emit the provenance banner, title, revision and content
//!   digest and MUST produce identical bytes for identical input.
//! - `Render_Cells` MUST fill the table, align all-numeric columns right,
//!   render JSON array/object cells as inline code and keep prose plain with
//!   Markdown escaping.
//! - `Render` MUST break `When` expressions and `Key` chords into indented
//!   inline-code lines and preserve `//` comments.
//! - `Table` MUST substitute `{Field}` templates, treat missing/null fields as
//!   `-` and type JSON array/object substitutions as code.
//! - `Cell_Of` MUST classify JSON arrays/objects as `Cell::Code` and all other
//!   values as `Cell::Auto`.
//! - `Family` MUST render descriptor fields as headers and the descriptor
//!   title.
//!
//! ## Limits
//!
//! - Covers sample tables, cells and expressions only; no filesystem or store
//!   access.
//!
//! Because: projections are committed artifacts, so their rendered bytes and
//! digest must not drift silently.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Render/`; each leaf owns one
//! test.

#[path = "Render/Render_Emits_Deterministic_Header_And_Digest.rs"]
pub mod Render_Emits_Deterministic_Header_And_Digest;

#[path = "Render/Render_Cells_Types_JSON_Cells_And_Aligns_Numeric_Columns.rs"]
pub mod Render_Cells_Types_JSON_Cells_And_Aligns_Numeric_Columns;

#[path = "Render/Render_Escapes_Prose_Cells.rs"]
pub mod Render_Escapes_Prose_Cells;

#[path = "Render/Render_Breaks_When_Comments_And_Key_Chords.rs"]
pub mod Render_Breaks_When_Comments_And_Key_Chords;

#[path = "Render/Table_Fills_Templates_And_Types_JSON_Substitutions.rs"]
pub mod Table_Fills_Templates_And_Types_JSON_Substitutions;

#[path = "Render/Cell_Of_Classifies_JSON_Types_And_Scalars.rs"]
pub mod Cell_Of_Classifies_JSON_Types_And_Scalars;

#[path = "Render/Family_Renders_Descriptor_Fields_And_Title.rs"]
pub mod Family_Renders_Descriptor_Fields_And_Title;

#[path = "Render/Support.rs"]
pub mod Support;
