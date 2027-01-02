//! # Hosted::Test::StageCache::Harness::IdentityOf: stage-cache test identity
//!
//! ## Contract
//!
//! - `Fn(Generator, Input, Configuration) -> Identity`: a `test-stage` identity
//!   named `slot` with the given generator, input digest and configuration
//!   digest.

/// A `test-stage` identity named `slot` with the given generator, input and
/// configuration.
pub fn Fn(Generator: &str, Input: &str, Configuration: &str) -> Identity {
	Identity::New("test-stage", "slot", Generator)
		.With_Input(Input)
		.With_Configuration(Configuration)
}

use Hosted::Stage::Cache::Identity;
