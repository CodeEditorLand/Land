//! # Operational::Migration::Safe: whether a change is safe
//!
//! ## Contract
//!
//! - `Fn(Change:&str) -> bool` MUST allow only the names in
//!   `Safe_Changes::Const`; any other change MUST be refused.
//!
//! ## Limits
//!
//! - Pure allow-list membership only.

pub fn Fn(Change:&str) -> bool {

	super::Safe_Changes::Const.iter().any(|Each| *Each == Change)
}
