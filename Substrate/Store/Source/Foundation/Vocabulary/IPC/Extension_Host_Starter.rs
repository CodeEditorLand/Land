//! # Store::Foundation::Vocabulary::IPC::Extension_Host_Starter: the `extensionHostStarter` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Extension_Host_Starter` IPC namespace
//!   category; each leaf holds one nameless `Const` naming its exact wire
//!   string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Extension_Host_Starter/Create_Extension_Host.rs"]
pub mod Create_Extension_Host;

#[path = "Extension_Host_Starter/Get_Exit_Info.rs"]
pub mod Get_Exit_Info;

#[path = "Extension_Host_Starter/Kill.rs"]
pub mod Kill;

#[path = "Extension_Host_Starter/Start.rs"]
pub mod Start;

#[path = "Extension_Host_Starter/Wait_For_Exit.rs"]
pub mod Wait_For_Exit;
