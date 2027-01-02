//! # Store::Foundation::Vocabulary::IPC::Language_Model_Endpoint: the `languageModelEndpoint` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Language_Model_Endpoint` IPC namespace
//!   category; each leaf holds one nameless `Const` naming its exact wire
//!   string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Describe;
pub mod Complete;
