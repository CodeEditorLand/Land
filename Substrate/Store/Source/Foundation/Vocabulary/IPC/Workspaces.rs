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

#[path = "Workspaces/Enter_Workspace.rs"]
pub mod Enter_Workspace;

#[path = "Workspaces/Get_Dirty_Workspaces.rs"]
pub mod Get_Dirty_Workspaces;

#[path = "Workspaces/Get_Folders.rs"]
pub mod Get_Folders;

#[path = "Workspaces/Get_Name.rs"]
pub mod Get_Name;

#[path = "Workspaces/Get_Recently_Opened.rs"]
pub mod Get_Recently_Opened;

#[path = "Workspaces/Get_Work_Space_Name.rs"]
pub mod Get_Work_Space_Name;

#[path = "Workspaces/Get_Workspace.rs"]
pub mod Get_Workspace;

#[path = "Workspaces/Get_Workspace_Folders.rs"]
pub mod Get_Workspace_Folders;

#[path = "Workspaces/Get_Workspace_Identifier.rs"]
pub mod Get_Workspace_Identifier;

#[path = "Workspaces/On_Did_Change_Workspace_Folders.rs"]
pub mod On_Did_Change_Workspace_Folders;

#[path = "Workspaces/On_Did_Change_Workspace_Name.rs"]
pub mod On_Did_Change_Workspace_Name;

#[path = "Workspaces/Remove_Folder.rs"]
pub mod Remove_Folder;

#[path = "Workspaces/Remove_Recently_Opened.rs"]
pub mod Remove_Recently_Opened;

#[path = "Workspaces/Remove_Work_Space_Folders.rs"]
pub mod Remove_Work_Space_Folders;

#[path = "Workspaces/Add_Folder.rs"]
pub mod Add_Folder;

#[path = "Workspaces/Add_Recently_Opened.rs"]
pub mod Add_Recently_Opened;

#[path = "Workspaces/Add_Work_Space_Folders.rs"]
pub mod Add_Work_Space_Folders;

#[path = "Workspaces/Clear_Recently_Opened.rs"]
pub mod Clear_Recently_Opened;

#[path = "Workspaces/Create_Untitled_Workspace.rs"]
pub mod Create_Untitled_Workspace;

#[path = "Workspaces/Delete_Untitled_Workspace.rs"]
pub mod Delete_Untitled_Workspace;
