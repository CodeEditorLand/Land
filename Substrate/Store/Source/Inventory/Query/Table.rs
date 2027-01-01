//! # Query::Table: the rows a caller captured, as one tracked input
//!
//! ## Contract
//!
//! - One Salsa input MUST hold the caller's captured rows (rails,
//!   subscriptions, published artefacts) whole.
//! - A capture inside a query MUST be refused; a partial capture MUST be
//!   refused.
//!
//! ## Limits
//!
//! - The boundary between observed and derived is a type, not a convention.
//! - Two captures with the same rows are the same input.

/// The rows one capture read, tracked.
#[salsa::input]
pub struct QueryTable {
	/// Every rail row, as `Rail::Read` returned it.
	pub Rails: Vec<Rail::Type>,

	/// Every subscription row, as `Subscription::Read` returned it.
	pub Subscriptions: Vec<Subscription::Type>,

	/// Every published artefact, as `Ask::Fn` returned it.
	pub Artefacts: Vec<Published>,
}

use crate::{
	Flow::Rail,
	Projection::Subscription,
	Runtime::Publish::Published::PublishPublished as Published,
};
