//! # Hosted::Test::StageCache::Harness::MarkerOf: marker over the canonical
//! output digest
//!
//! ## Contract
//!
//! - `Fn(Identity, Outputs) -> Marker`: a `Test.Stage` marker whose output
//!   digest is `Digest_Outputs(&Outputs)` and whose rows are the given outputs.

/// A `Test.Stage` marker over the canonical output digest and output rows.
pub fn Fn(Identity: &Identity, Outputs: Vec<Output>) -> Marker {
	let Digest = Digest_Outputs(&Outputs);

	Marker::New("Test.Stage", Identity, &Digest, Outputs)
}

use Hosted::Stage::Cache::{Digest_Outputs, Identity, Marker, Output};
