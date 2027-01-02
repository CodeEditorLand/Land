//! # Hosted::ExtensionCompatibility::Dependency::Is_Valid_Extension_ID: whether an extension identifier has the publisher.name shape

/// Whether an extension identifier has the `publisher.name` shape.
pub fn Fn(Identifier: &str) -> bool {
	let Identifier = Identifier.trim();

	let Some((Publisher, Name)) = Identifier.split_once('.') else {
		return false;
	};

	!Publisher.is_empty()
		&& !Name.is_empty()
		&& !Name.contains('.')
		&& Identifier.chars().all(|Character| {
			!Character.is_whitespace() && !Character.is_control()
		})
}
