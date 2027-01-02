//! # Store::Foundation::Vocabulary::IPC::Lifecycle: the `lifecycle` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Lifecycle` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Lifecycle/Advance_Phase.rs"]
pub mod Advance_Phase;

#[path = "Lifecycle/Get_Phase.rs"]
pub mod Get_Phase;

#[path = "Lifecycle/When_Phase.rs"]
pub mod When_Phase;

#[path = "Lifecycle/Set_Phase.rs"]
pub mod Set_Phase;

#[path = "Lifecycle/Request_Shutdown.rs"]
pub mod Request_Shutdown;
