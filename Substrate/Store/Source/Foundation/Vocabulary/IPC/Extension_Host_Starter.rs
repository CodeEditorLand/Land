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

pub mod Create_Extension_Host;
pub mod Get_Exit_Info;
pub mod Kill;
pub mod Start;
pub mod Wait_For_Exit;
