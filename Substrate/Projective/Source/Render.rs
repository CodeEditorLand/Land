//! # Projective::Render: the shared projection renderer
//!
//! ## Contract
//!
//! - `Render::Fn` MUST emit the provenance banner, the title, revision and a
//!   Markdown table with deterministic bytes.
//! - `Table::Fn` MUST fill each column template from the row; a JSON
//!   array/object cell is code, other cells are auto.
//! - `Plan::Struct`/`Column::Struct` MUST be the only projection shape;
//!   `Render_Cells::Fn` MUST be the one table writer.
//!
//! ## Limits
//!
//! - Rendering only; domain projections and their row readers stay in their
//!   owners.
//! - No file I/O here; `File::Write::Fn`/`File::Gate::Fn` own that.
//!
//! ## Categories
//!
//! - `Cells` groups the typed cell model and the table writers: `Cell`,
//!   `Cell_Of`, `Render_Cells`, `Table` and the private `Text` helpers.
//! - `Tables` groups the projection shape and its renderers: `Column`, `Family`,
//!   `Plan` and `Render`.
//!
//! Both categories are public and re-exported at this root, so every original
//! public path (`Render::<Child>`) remains valid; the private `Text` helper
//! stays private.

pub mod Cells;

pub mod Tables;

pub use Cells::*;

pub use Tables::*;
