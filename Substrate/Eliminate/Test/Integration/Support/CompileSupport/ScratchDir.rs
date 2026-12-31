//! # Eliminate::Test::Integration::Support::ScratchDir: A scratch directory owned by a single `compile` invocation.
//!
//!
//! The directory is removed when the guard drops, so the source file and
//! rustc's metadata output live and die together.  Two tests - or two
//! concurrent runs of this test binary - therefore never share a path, which
//! is what made a fixed name in the process-wide temp directory racy.

pub struct ScratchDirectory(std::path::PathBuf);

#[path = "ScratchDir/ImplDrop.rs"]
pub mod ImplDrop;

#[path = "ScratchDir/New.rs"]
pub mod New;

#[path = "ScratchDir/At.rs"]
pub mod At;

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	CompileSupport::{
		AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles,
		AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles,
		Compile::Fn as Compile,
	},
	TransformSupport::{
		AssertEliminates::Fn as assert_eliminates,
		AssertUnchanged::Fn as assert_unchanged,
		Norm::Fn as norm,
		Transform::Fn as transform,
		TransformWith::Fn as transform_with,
	},
};
