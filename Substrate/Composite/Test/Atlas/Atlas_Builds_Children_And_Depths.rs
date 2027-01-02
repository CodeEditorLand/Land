//! # Composite::Test::Atlas::Atlas_Builds_Children_And_Depths: atlas builds children and depths

#[test]
fn Fn() {
	let Each = Sample();

	assert_eq!(Each.Count(), 4);

	assert_eq!(Each.Depth("Land"), Some(0));

	assert_eq!(Each.Depth("Land/Element/Exchange/Cases.rs"), Some(3));

	assert_eq!(Each.Children("Land/Element").len(), 1);

	assert!(Each.Find("Land/Element/Exchange").is_some());

	assert!(Each.Check().is_ok());
}

use Composite::Structure::Atlas::{
	Atlas::AtlasAtlas as Atlas,
	Node::Struct as Node,
};

use crate::Support::Sample::Fn as Sample;
