//! # Store::Foundation::Vocabulary::IPC::GitHub::Credentials_Get_Token: wire method `githubCredentials:getToken`
//!
//! ## Contract
//!
//! - `Const`: `githubCredentials:getToken`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `githubCredentials:getToken`.
///
/// Used by: Mountain (`WindServiceHandlers/GitHub/CredentialsGetToken.rs`),
/// Wind (`githubCredentials`).
pub const Const: &str = "githubCredentials:getToken";
