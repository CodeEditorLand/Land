//! # Operational::Activation::Outcome: the outcome of one invocation
//!
//! ## Contract
//!
//! - `ActivationOutcomeEnum` MUST be the outcome of one invocation:
//!   `Completed`, `Refused`, `Failed`.
//!
//! ## Limits
//!
//! - Declared through `Carrier::Define_Closed_Enum!`; `Name`, `Parse` and `All`
//!   wrap the generated `ALL`/`As_Str`/`From_Str`.

#[path = "Outcome/All.rs"]
pub mod All;

#[path = "Outcome/Name.rs"]
pub mod Name;

#[path = "Outcome/Parse.rs"]
pub mod Parse;

::Carrier::Define_Closed_Enum!(
	ActivationOutcomeEnum,
	Labels = ["completed", "refused", "failed"],
	Completed,
	Refused,
	Failed
);
