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

#[path = "GitHub/Acquire_Anonymous_Client.rs"]
pub mod Acquire_Anonymous_Client;

#[path = "GitHub/Acquire_Client.rs"]
pub mod Acquire_Client;

#[path = "GitHub/Release_Client.rs"]
pub mod Release_Client;

#[path = "GitHub/Request.rs"]
pub mod Request;

#[path = "GitHub/Cancel_Request.rs"]
pub mod Cancel_Request;

#[path = "GitHub/Credentials_Resolve_Client.rs"]
pub mod Credentials_Resolve_Client;

#[path = "GitHub/Credentials_Get_Token.rs"]
pub mod Credentials_Get_Token;
