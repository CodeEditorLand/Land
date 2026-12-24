//! # Graph::Structure::Port::Text: Port::Text

use super::Struct as Port;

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
