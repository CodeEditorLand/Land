//! # LibraryStore::Build::Check::Run::Model::Projections: composition, projection, selection and view checks
//!
//! Router for the projection children; each child owns its contract.

#[path = "Composition.rs"]
pub mod Composition;

#[path = "Element_Changes_Projection_Current.rs"]
pub mod Element_Changes_Projection_Current;

#[path = "Projection_Honours_Selection.rs"]
pub mod Projection_Honours_Selection;

#[path = "Projection_Tables.rs"]
pub mod Projection_Tables;

#[path = "View.rs"]
pub mod View;
