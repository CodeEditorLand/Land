//! # Composite::Vocabulary::Dialect::Operation: the closed assembly-operation vocabulary
//!
//! ## Contract
//!
//! - `DialectOperation::Enum` is the closed family of operations an assembly
//!   dialect declares: `Capability` (`"capability"`) and `Material`
//!   (`"material"`), with `ALL`, `As_Str` and `From_Str` derived from the
//!   canonical labels.
//! - `DialectOperation::ALL` and `As_Str` are the one operation vocabulary: the
//!   Exchange dialect catalog, export projection, catalog summary and CLI read
//!   their operation labels here instead of a local constant list.
//!
//! ## Limits
//!
//! - Vocabulary only: which operation a dialect declares and each operation's
//!   payload stay with the dialect and export owners.

// Closed assembly-operation family (`Dialect::Operations` labels).
::Carrier::Define_Closed_Module!(
	DialectOperation,
	Labels = ["capability", "material"],
	Default = Capability,
	Capability,
	Material
);
