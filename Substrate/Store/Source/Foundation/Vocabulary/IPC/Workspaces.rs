//! # Store::Foundation::Vocabulary::IPC::Workspaces: the `workspaces` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Workspaces` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Enter_Workspace;
pub mod Get_Dirty_Workspaces;
pub mod Get_Folders;
pub mod Get_Name;
pub mod Get_Recently_Opened;
pub mod Get_Work_Space_Name;
pub mod Get_Workspace;
pub mod Get_Workspace_Folders;
pub mod Get_Workspace_Identifier;
pub mod On_Did_Change_Workspace_Folders;
pub mod On_Did_Change_Workspace_Name;
pub mod Remove_Folder;
pub mod Remove_Recently_Opened;
pub mod Remove_Work_Space_Folders;
pub mod Add_Folder;
pub mod Add_Recently_Opened;
pub mod Add_Work_Space_Folders;
pub mod Clear_Recently_Opened;
pub mod Create_Untitled_Workspace;
pub mod Delete_Untitled_Workspace;
