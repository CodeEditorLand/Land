//! # LibraryStore::Build::Model::Subscriptions: render the Subscription projection

/// Render the Subscription projection.
pub fn Fn(
	Element: &str,

	Revision: &str,

	Rows: &[crate::Projection::Subscription::Type],
) -> String {
	let Table: Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Rail.clone(),
				Each.Consumer.clone(),
				Each.Detail.clone(),
			]
		})
		.collect();

	Projective::Render::Render::Fn(
		Element,
		"Subscriptions",
		Revision,
		&["ID", "Rail", "Consumer", "Detail"],
		&Table,
	)
}

use super::*;
