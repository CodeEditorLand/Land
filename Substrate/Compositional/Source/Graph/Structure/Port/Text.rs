//! # Graph::Structure::Port::Text: Port::Text

/// The port's canonical line.
pub fn Fn(Port:&super::Struct) -> String {

	format!(
		"port\t{}\t{}\t{}",

		Port.Body.Name,

		Port.Body.Direction.As_Str(),

		Port.Body.Kind.As_Str()
	)
}
