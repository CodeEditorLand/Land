//! # Operational::Activation::Reason: why an activation happened
//!
//! ## Contract
//!
//! - `ActivationReason` MUST be why an activation happened (or did not):
//!   `Requested`, `Cued`, `Allowed`, `Blocked`, `Excluded`, `Reused`.
//!
//! ## Limits
//!
//! - Declared through `Carrier::Define_Closed_Enum!`; `Name`, `Parse` and `All`
//!   wrap the generated `ALL`/`As_Str`/`From_Str`.

#[path = "Reason/All.rs"]
pub mod All;

#[path = "Reason/Name.rs"]
pub mod Name;

#[path = "Reason/Parse.rs"]
pub mod Parse;

::Carrier::Define_Closed_Enum!(
	ActivationReason,
	Labels = ["requested", "cued", "allowed", "blocked", "excluded", "reused"],
	Requested,
	Cued,
	Allowed,
	Blocked,
	Excluded,
	Reused
);
