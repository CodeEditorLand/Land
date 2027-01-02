//! # Store::Foundation::Vocabulary::Mechanism::Service_Decorator: a `service-decorator<T>('id')` declaration
//!
//! ## Contract
//!
//! - `Const`: `service-decorator`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A `service-decorator<T>('id')` declaration.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Declaration::Services`
/// collector).
pub const Const: &str = "service-decorator";
