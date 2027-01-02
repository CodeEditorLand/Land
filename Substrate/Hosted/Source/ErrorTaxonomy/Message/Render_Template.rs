//! # Hosted::ErrorTaxonomy::Message::Render_Template: fill `{Placeholder}` names in one message template

/// Fill `{Placeholder}` names in one message template from `Values`; missing
/// names stay verbatim.
pub fn Fn(Template: &str, Values: &[(&str, &str)]) -> String {
	let mut Output = String::with_capacity(Template.len());

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		Output.push_str(&Rest[..Open]);

		let After = &Rest[Open + 1..];

		if let Some(Close) = After.find('}') {
			let Name = &After[..Close];

			if !Name.is_empty()
				&& Name
					.chars()
					.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
			{
				if let Some((_, Value)) =
					Values.iter().find(|(Key, _)| *Key == Name)
				{
					Output.push_str(Value);
				} else {
					Output.push('{');

					Output.push_str(Name);

					Output.push('}');
				}

				Rest = &After[Close + 1..];

				continue;
			}
		}

		Output.push('{');

		Rest = After;
	}

	Output.push_str(Rest);

	Output
}
