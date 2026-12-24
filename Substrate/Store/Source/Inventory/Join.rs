//! # LibraryStore::Inventory::Join: N2 joins that turn typed rows into surface rows
//!
//! ## Contract
//!
//! - `Proxy_Methods` MUST resolve a proxy's `Interface` against `Schema`
//!   declarations to one surface per method.
//! - `Command_Routes` MUST join a `Route` to its `Command` with module and line
//!   as source; `Service_Boundaries` MUST join a `Boundary` to its `Service`
//!   with channels as signature.
//! - A proxy without interface declaration, a route without command, or a
//!   boundary without service MUST produce no row (a census hole, not a guess).
//!
//! ## Limits
//!
//! - Derived surface rows only; each join is one table scan and the census
//!   counts joined rows.
//! - No prose census.

use crate::Interface::Boundary;
use crate::Contract::Command;
use crate::Contract::Proxy;
use crate::Contract::Route;
use crate::Inventory::S2;
use crate::Contract::Schema;
use crate::Contract::Service;
use crate::Inventory::Surface;

/// The S2 rows derived from one surface inventory.
pub struct Surface_S2 {
	/// One invocation per derived surface, ordered per plane.
	pub Invocations:Vec<S2::Family::Invocation::Type>,

	/// One sequence per plane, its steps the plane's invocation ids.
	pub Sequences:Vec<S2::Family::Sequence::Type>,
}

pub mod S2_From_Surfaces;

pub mod Proxy_Methods;

pub mod Command_Routes;

pub mod Flows_From_Sequences;

pub mod Shapes_From_Schemas;

pub mod Service_Boundaries;

