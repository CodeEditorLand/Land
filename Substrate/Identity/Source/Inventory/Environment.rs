//! # Identity::Inventory::Environment: one variable the capture asks for
//!
//! ## Contract
//!
//! - `InventoryEnvironment` records one environment `Name` and the `Class` that
//!   says who sets it.
//! - `MUST` keep the name and its class in one entry so the reader and the
//!   directive writer see the same list.
//! - Refuses a name without a class when constructing `InventoryEnvironment`
//!   (mechanism: type requires both fields).
//! - `MUST NOT` store an environment value: this is the declaration, not the
//!   read.
//!
//! ## Limits
//!
//! - Does not read or validate the variable's value; the caller's lookup
//!   supplies it.
//! - Does not enforce that `Class` matches a particular spelling;
//!   `Class::InventoryClass` owns the classes.
//!
//! Because: the reader and the directive writer consume different facts from
//! one entry, so one list keeps them in step.

/// One environment name the capture may read, with who sets it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InventoryEnvironment {
	/// The name the capture passes to its lookup.
	pub Name: String,

	/// Who sets the value, which decides whether a change is watched.
	pub Class: super::Class::InventoryClass,
}

// Carrier subject Kind for one inventory environment row.
Carrier::Define_Container_Kind!(
	EnvironmentKind,
	"IdentityInventoryEnvironment",
	InventoryEnvironment
);

/// Canonical Container row carrying one inventory environment row as its Body.
pub type EnvironmentContainer = Carrier::Container<EnvironmentKind>;

/// Canonical Item-role alias for one inventory environment row Container row.
pub type EnvironmentNotice = Carrier::Notice<EnvironmentKind>;

impl InventoryEnvironment {
	/// Wraps one inventory environment row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> EnvironmentContainer {
		EnvironmentContainer::From_Body(NoticeID.into(), self.clone())
	}
}
