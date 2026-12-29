//! # Hosted::Test::Behavior::Workspace: workspace manifest declarations and excluded-directory filter
//!
//! ## Contract
//!
//! - `Excludes_Matches_Workspace_Path_Boundaries`: `Workspace::Excludes` MUST
//!   match excluded paths at a path boundary only.
//! - `Element_Directories_Skips_Excluded_Workspace_Elements`:
//!   `Workspace::{Parse, Read, Exclude_List, Excludes_Path, Relative_Path,
//!   Element_Directories}` MUST derive exclusions from the root manifest's
//!   `[workspace] exclude` list and skip excluded Element directories.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Workspace/Excludes_Matches_Workspace_Path_Boundaries.rs"]
pub mod Excludes_Matches_Workspace_Path_Boundaries;

#[path = "Workspace/Element_Directories_Skips_Excluded_Workspace_Elements.rs"]
pub mod Element_Directories_Skips_Excluded_Workspace_Elements;
