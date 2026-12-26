//! # Reducer::Run::Derive: derive family rows from their source facts
//!
//! ## Categories
//!
//! - `Graph` groups the capability, connection, index and subscription derives:
//!   `Capability_Derive`, `Connection_Derive`, `Index_Derive` and
//!   `Subscription_Derive`.
//! - `View` groups the view-shape derives: `Column_Derive`, `Feature_Derive`,
//!   `Listener_Derive`, `Position_Derive`, `Selection_Derive`, `Tree_Derive`
//!   and `View_Derive`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Derive::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Derive/Graph.rs"]
pub mod Graph;

#[path = "Derive/View.rs"]
pub mod View;

pub use Graph::*;

pub use View::*;
