//! # Store::Foundation::Vocabulary::IPC::Extension_Host_Debug_Service: the `extensionhostdebugservice` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Extension_Host_Debug_Service` IPC namespace
//!   category; each leaf holds one nameless `Const` naming its exact wire
//!   string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Extension_Host_Debug_Service/Attach_Session.rs"]
pub mod Attach_Session;

#[path = "Extension_Host_Debug_Service/Close.rs"]
pub mod Close;

#[path = "Extension_Host_Debug_Service/Reload.rs"]
pub mod Reload;

#[path = "Extension_Host_Debug_Service/Terminate_Session.rs"]
pub mod Terminate_Session;
