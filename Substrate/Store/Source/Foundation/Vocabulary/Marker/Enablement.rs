//! # Store::Foundation::Vocabulary::Marker::Enablement: the `Enablement` marker: the disabled-list bridge already ran
//!
//! ## Contract
//!
//! - `Const`: `extensions:setDisabled`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The `Enablement` marker: the disabled-list bridge already ran.
///
/// Used by: Rest (`Rewrite::Shapes::Program::Enablement`), the
/// `Enablement/*.ts` programs. Same spelling as
/// `IPC::Extensions::Set_Disabled::Const`.
pub const Const: &str =
	crate::Foundation::Vocabulary::IPC::Extensions::Set_Disabled::Const;
