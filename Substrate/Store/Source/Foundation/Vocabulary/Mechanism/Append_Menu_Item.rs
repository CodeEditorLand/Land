//! # Store::Foundation::Vocabulary::Mechanism::Append_Menu_Item: an `appendMenuItem`/`appendMenuItems` call
//!
//! ## Contract
//!
//! - `Const`: `appendMenuItem`; the mechanism id this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// An `appendMenuItem`/`appendMenuItems` call.
///
/// Used by: Store (Mechanism rows), Rest (`Fact::Member::Menus`
/// collector).
pub const Const: &str = "appendMenuItem";
