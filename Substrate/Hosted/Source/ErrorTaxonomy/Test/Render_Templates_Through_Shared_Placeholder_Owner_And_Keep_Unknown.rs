//! # Hosted::ErrorTaxonomy::Test::Render_Templates_Through_Shared_Placeholder_Owner_And_Keep_Unknown: render templates through shared placeholder owner and keep unknown

#[test]
fn Fn() {
	for Each in ENTRIES {
		assert_eq!(
			Render_Message::Fn(Each, &[]),
			Render_Template::Fn(Each.Message, &[])
		);

		let Missing = Render_Message::Fn(Each, &[]);

		for Placeholder in Template_Placeholders::Fn(Each.Message) {
			assert!(
				Missing.contains(&format!("{{{Placeholder}}}")),
				"{}",
				Each.Code
			);
		}
	}

	let Entry = Find::Fn("common.filesystem.not-found").expect("not-found row");

	assert_eq!(
		Render_Message::Fn(Entry, &[("Path", "/tmp/a")]),
		Render_Template::Fn(Entry.Message, &[("Path", "/tmp/a")])
	);

	assert!(
		Render_Message::Fn(Entry, &[("Path", "/tmp/a")]).contains("/tmp/a")
	);

	assert!(Render_Message::Fn(Entry, &[]).contains("{Path}"));
}

use super::super::Lookup::Find;
use super::super::Message::Render_Message;
use super::super::Message::Render_Template;
use super::super::Message::Template_Placeholders;
