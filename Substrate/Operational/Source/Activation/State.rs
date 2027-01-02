//! # Operational::Activation::State: the state of one activation
//!
//! ## Contract
//!
//! - `ActivationStateEnum` MUST be the state of one activation: `Idle`,
//!   `Ready`, `Active`, `Suspended`, `Stopped`, `Failed`.
//!
//! ## Limits
//!
//! - Declared through `Carrier::Define_Closed_Enum!`; `Can_Transition`, `Name`,
//!   `Parse` and `All` wrap the generated `ALL`/`As_Str`/`From_Str`.

#[path = "State/All.rs"]
pub mod All;

#[path = "State/Can_Transition.rs"]
pub mod Can_Transition;

#[path = "State/Name.rs"]
pub mod Name;

#[path = "State/Parse.rs"]
pub mod Parse;

::Carrier::Define_Closed_Enum!(
	ActivationStateEnum,
	Labels = ["idle", "ready", "active", "suspended", "stopped", "failed"],
	Idle,
	Ready,
	Active,
	Suspended,
	Stopped,
	Failed
);
