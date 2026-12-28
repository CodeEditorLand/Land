//! # Eliminate::Test::Syntactic::ResolveLogLevelInlined: Assert a method-chain initialiser used as a method receiver in a tail
//!
//! expression returning an owned value is inlined.

#[test]
fn Fn() {

	assert_eliminates(
		r#"pub fn Resolve() -> LevelFilter {
            let EnvironmentLogLevel = std::env::var("RUST_LOG")
                .ok()
                .and_then(|s| s.parse::<LevelFilter>().ok());

            EnvironmentLogLevel.unwrap_or(if cfg!(debug_assertions) {
                LevelFilter::Debug
            } else {
                LevelFilter::Info
            })
        }"#,
		r#"pub fn Resolve() -> LevelFilter {
            std::env::var("RUST_LOG")
                .ok()
                .and_then(|s| s.parse::<LevelFilter>().ok())
                .unwrap_or(if cfg!(debug_assertions) {
                    LevelFilter::Debug
                } else {
                    LevelFilter::Info
                })
        }"#,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
