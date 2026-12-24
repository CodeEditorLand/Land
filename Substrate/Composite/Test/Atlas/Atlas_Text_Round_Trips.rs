//! # Composite::Test::Atlas::Atlas_Text_Round_Trips

use Composite::Structure::Atlas::{Atlas::Struct as Atlas, Node::Struct as Node};

use crate::Support::Sample::Fn as Sample;

#[test]
fn Fn() {
	let Each = Sample();

	let Parsed = Atlas::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest, Parsed.Digest);
}
