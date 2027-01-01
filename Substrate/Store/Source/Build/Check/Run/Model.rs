//! # LibraryStore::Build::Check::Run::Model: projection, model and source-declaration checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Projections` groups the projection checks: `Composition`,
//!   `Element_Changes_Projection_Current`, `Projection_Honours_Selection`,
//!   `Projection_Tables` and `View`.
//! - `Sources` groups the source-declaration checks:
//!   `Every_Document_Event_Is_Modelled`, `Every_Extension_Point_Is_Modelled`,
//!   `Every_State_Enum_Is_Modelled`, `Every_State_Event_Is_Modelled`,
//!   `Keybinding`, `Position` and `Requirement`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Model::<Child>`) remains valid.

pub mod Projections;

pub mod Sources;

pub use Projections::*;

pub use Sources::*;
