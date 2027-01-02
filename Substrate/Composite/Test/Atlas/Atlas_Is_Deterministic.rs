//! # Composite::Test::Atlas::Atlas_Is_Deterministic: atlas is deterministic

#[test]
fn Fn() {
	assert_eq!(
		Sample().Digest,
		Atlas::New(Sample().Nodes.into_iter().rev().collect())
			.expect("reversed")
			.Digest
	);
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node::Struct as Node,
};

use crate::Support::Sample::Fn as Sample;
