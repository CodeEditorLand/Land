//! # Composite::Test::Atlas::Atlas_Is_Deterministic

#[test]
fn Fn() {
	let Forward = Sample();

	let Reverse = Atlas::New(Sample().Nodes.into_iter().rev().collect())
		.expect("reversed");

	assert_eq!(Forward.Digest, Reverse.Digest);
}

use Composite::Structure::Atlas::{Atlas::Struct as Atlas, Node::Struct as Node};

use crate::Support::Sample::Fn as Sample;
