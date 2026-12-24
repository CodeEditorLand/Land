//! # Graph::Structure::Port: Port

/// One port on a cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Struct {
	/// The port name.
	pub Name:String,

	/// The direction from the cell's point of view.
	pub Direction:Port_Direction,

	/// What the port carries.
	pub Kind:Port_Kind,
}

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

use crate::Graph::Vocabulary::Port_Direction::Enum as Port_Direction;
use crate::Graph::Vocabulary::Port_Kind::Enum as Port_Kind;
