//! # Store::Foundation::Vocabulary::IPC::GitHub: `github` and `githubCredentials` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `GitHub` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Acquire_Anonymous_Client;
pub mod Acquire_Client;
pub mod Release_Client;
pub mod Request;
pub mod Cancel_Request;
pub mod Credentials_Resolve_Client;
pub mod Credentials_Get_Token;
