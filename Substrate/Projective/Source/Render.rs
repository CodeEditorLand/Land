//! # Projective::Render: the shared projection renderer
//!
//! ## Contract
//!
//! - `Render::Fn` MUST emit the provenance banner, the title, revision and a
//!   Markdown table with deterministic bytes.
//! - `Table::Fn` MUST fill each column template from the row; a JSON
//!   array/object cell is code, other cells are auto.
//! - `Plan::RenderPlanRow`/`Column::RenderColumn` MUST be the only projection shape;
//!   `Render_Cells::Fn` MUST be the one table writer.
//!
//! ## Limits
//!
//! - Rendering only; domain projections and their row readers stay in their
//!   owners.
//! - No file I/O here; `File::Write::Fn`/`File::Gate::Fn` own that.
//!
//! Schema index: this file declares the typed cell model and table writers
//! (`Cell`, `Cell_Of`, `Render_Cells`, `Table`), the projection shape and
//! renderers (`Column`, `Family`, `Plan`, `Render`) and the private `Text`
//! helper; it holds no definition of its own.

#[path = "Render/Cell.rs"]
pub mod Cell;

#[path = "Render/Cell_Of.rs"]
pub mod Cell_Of;

#[path = "Render/Render_Cells.rs"]
pub mod Render_Cells;

#[path = "Render/Table.rs"]
pub mod Table;

#[path = "Render/Text.rs"]
mod Text;

#[path = "Render/Column.rs"]
pub mod Column;

#[path = "Render/Family.rs"]
pub mod Family;

#[path = "Render/Plan.rs"]
pub mod Plan;

#[path = "Render/Render.rs"]
pub mod Render;
