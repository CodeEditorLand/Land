//! # LibraryStore::Build::Check::Run::Model::Sources: document, extension-point, state, keybinding, position and requirement checks
//!
//! Router for the source children; each child owns its contract.

#[path = "Every_Document_Event_Is_Modelled.rs"]
pub mod Every_Document_Event_Is_Modelled;

#[path = "Every_Extension_Point_Is_Modelled.rs"]
pub mod Every_Extension_Point_Is_Modelled;

#[path = "Every_State_Enum_Is_Modelled.rs"]
pub mod Every_State_Enum_Is_Modelled;

#[path = "Every_State_Event_Is_Modelled.rs"]
pub mod Every_State_Event_Is_Modelled;

#[path = "Keybinding.rs"]
pub mod Keybinding;

#[path = "Position.rs"]
pub mod Position;

#[path = "Requirement.rs"]
pub mod Requirement;
