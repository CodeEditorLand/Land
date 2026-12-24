//! # LibraryStore::Build::Check::Run::Boundary: boundary, event, export, exit and machine checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Boundary_Matches_Derive;

pub mod Every_Boundary_Names_A_Service;

pub mod Every_Event_Names_A_StateFamily;

pub mod Every_Exit_Is_Modelled;

pub mod Every_Export_Has_A_Dialect;

pub mod Machine;
