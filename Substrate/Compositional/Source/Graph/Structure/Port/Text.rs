//! # Graph::Structure::Port::Text: Port::Text

impl Port {
	/// The port's canonical line.
	pub fn Text(&self) -> String {
		format!(
			"port\t{}\t{}\t{}",
			self.Name,
			self.Direction.Name(),
			self.Kind.Name()
		)
	}
}

use super::StructurePort as Port;
