//! # Composite::Test::Atlas::Atlas_Text_Round_Trips: atlas text round trips

#[test]
fn Fn() {
	let Each = Sample();

	let Parsed = Atlas::Parse(&Each.Text()).expect("parse");

	assert_eq!(Each, Parsed);

	assert_eq!(Each.Digest, Parsed.Digest);
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node::Struct as Node,
};

use crate::Support::Sample::Fn as Sample;
