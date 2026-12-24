//! # Eliminate::Test::Integration::Support::ScratchDir: A scratch directory owned by a single `compile` invocation.
//!
//!
//! The directory is removed when the guard drops, so the source file and
//! rustc's metadata output live and die together.  Two tests - or two
//! concurrent runs of this test binary - therefore never share a path, which
//! is what made a fixed name in the process-wide temp directory racy.

pub struct Struct(std::path::PathBuf);

#[path = "ScratchDir/ImplDrop.rs"]
pub mod ImplDrop;
#[path = "ScratchDir/New.rs"]
pub mod New;
#[path = "ScratchDir/At.rs"]
pub mod At;

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::Compile::Fn as Compile;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;
