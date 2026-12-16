//! # Query::Tables: the rows a caller captured, as one tracked input
//!
//! ## What this is
//!
//! One Salsa input holding the rows the caller read from redb: rails,
//! subscriptions and published artefacts.
//!
//! ## Why it exists
//!
//! Salsa invalidates from inputs, and the capture is the only thing that reads
//! the world. Putting the rows here means the boundary between "what the caller
//! observed" and "what a query derived" is a type, not a convention: two
//! captures with the same rows are the same input, and a changed row is a new
//! one.
//!
//! ## What it refuses
//!
//! - A capture inside a query: the input is set by the caller, so no tracked
//!   function performs I/O.
//! - A partial capture: each table arrives whole, so a query cannot answer from
//!   half a table and memoise the other half.

use crate::{Publish::Published, Rail, Subscription};

/// The rows one capture read, tracked.
#[salsa::input]
pub struct Struct {

	/// Every rail row, as `Rail::Read` returned it.
	pub Rails:Vec<Rail::Type>,

	/// Every subscription row, as `Subscription::Read` returned it.
	pub Subscriptions:Vec<Subscription::Type>,

	/// Every published artefact, as `Ask::Fn` returned it.
	pub Artefacts:Vec<Published>,
}
