//! # Hosted::ErrorTaxonomy::Message::Template_Placeholders: distinct `{Placeholder}` names in first-seen order

/// Distinct `{Placeholder}` names in one template, in first-seen order.
pub fn Fn(Template: &'static str) -> Vec<&'static str> {
	let mut Names: Vec<&'static str> = Vec::new();

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		let After = &Rest[Open + 1..];

		if let Some(Close) = After.find('}') {
			let Name = &After[..Close];

			if !Name.is_empty()
				&& Name
					.chars()
					.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
			{
				if !Names.contains(&Name) {
					Names.push(Name);
				}

				Rest = &After[Close + 1..];

				continue;
			}
		}

		Rest = After;
	}

	Names
}
