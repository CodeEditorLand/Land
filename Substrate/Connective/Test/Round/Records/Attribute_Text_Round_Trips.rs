//! # Connective::Test::Round::Attribute_Text_Round_Trips: attribute text round trips

#[test]
fn Fn() {
	let Attribute = Attribute::New::Fn("mode", "fast");

	let Text = Attribute::Text::Fn(&Attribute);

	assert_eq!(Text, "attr\tmode\tfast");

	assert!(Attribute::Check::Fn(&Attribute).is_ok());

	let Parsed = Attribute::Parse::Fn(&Text).expect("parse");

	assert_eq!(Parsed, Attribute);

	assert_eq!(Attribute::Text::Fn(&Parsed), Text);

	assert_eq!(Attribute::Parse::Fn(""), None);

	assert_eq!(Attribute::Parse::Fn("attr\tmode"), None);

	assert_eq!(Attribute::Parse::Fn("attr\t\tfast"), None);

	assert_eq!(Attribute::Parse::Fn("attr\tmode\tfast\textra"), None);

	assert_eq!(Attribute::Parse::Fn("port\tmode\tfast"), None);

	assert_eq!(Attribute::Parse::Fn("attr\tmode\tfast\n"), None);
}

use Compositional::Graph::Structure::Attribute;
