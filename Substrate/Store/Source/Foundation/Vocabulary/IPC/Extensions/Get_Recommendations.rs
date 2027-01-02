//! # Store::Foundation::Vocabulary::IPC::Extensions::Get_Recommendations: wire method `extensions:getRecommendations`
//!
//! ## Contract
//!
//! - `Const`: `extensions:getRecommendations`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `extensions:getRecommendations`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Extensions/ExtensionsRouter.rs`), Wind
/// (`extensions`).
pub const Const: &str = "extensions:getRecommendations";
