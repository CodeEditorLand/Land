//! # Graph::Structure::Attribute::Text: Attribute::Text

/// The attribute's canonical line.
pub fn Fn(Attribute:&super::Struct) -> String {

	format!("attr\t{}\t{}", Attribute.Body.Name, Attribute.Body.Value)
}
