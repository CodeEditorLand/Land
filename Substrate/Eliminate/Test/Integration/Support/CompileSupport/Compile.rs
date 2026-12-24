//! # Eliminate::Test::Integration::Support::Compile: Write `Code` to a temp file and invoke
//!
//! `rustc --edition=2024 --crate-type=lib` on it.  Panics when rustc exits
//! non-zero.
//!
//! `Label` identifies the test (e.g. `"Simple__SimpleInline"`) and is used for
//! the scratch directory and source filename.
//!
//! Set `SKIP_COMPILE=1` to bypass the compile step.

pub fn Fn(Code:&str, Label:&str) {
	if std::env::var("SKIP_COMPILE").as_deref() == Ok("1") {
		return;
	}

	let Scratch = ScratchDir::New(Label);

	let SrcPath = Scratch.At().join(format!("eliminate_integ_{}.rs", Label));

	{
		let mut F = std::fs::File::create(&SrcPath).unwrap_or_else(|E| {
			panic!("create temp file {}: {}", SrcPath.display(), E)
		});

		F.write_all(Code.as_bytes()).unwrap_or_else(|E| {
			panic!("write temp file {}: {}", SrcPath.display(), E)
		});
	}

	let Out = std::process::Command::new("rustc")
		.arg("--edition=2024")
		.arg("--crate-type=lib")
		.arg("--emit=metadata")
		.arg("--out-dir")
		.arg(Scratch.At())
		.arg(&SrcPath)
		.output()
		.unwrap_or_else(|E| {
			panic!(
				"failed to launch rustc - ensure rustc is in PATH (or set \
				 SKIP_COMPILE=1): {}",
				E
			)
		});

	use std::io::Write;

	if !Out.status.success() {
		// Keep the scratch tree so the exact source rustc saw survives the
		// panic for inspection.
		let Kept = Scratch.At().to_path_buf();

		std::mem::forget(Scratch);

		panic!(
			"transformed code did not compile for {} (scratch kept at \
			 {}):\n\nSOURCE:\n{}\n\nSTDERR:\n{}",
			Label,
			Kept.display(),
			Code,
			String::from_utf8_lossy(&Out.stderr),
		);
	}
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::TransformSupport::Transform::Fn as transform;
use crate::Support::TransformSupport::TransformWith::Fn as transform_with;
use crate::Support::TransformSupport::Norm::Fn as norm;
use crate::Support::TransformSupport::AssertEliminates::Fn as assert_eliminates;
use crate::Support::TransformSupport::AssertUnchanged::Fn as assert_unchanged;
use crate::Support::CompileSupport::ScratchDir::Struct as ScratchDir;
use crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn as assert_eliminates_and_compiles;
use crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn as assert_unchanged_and_compiles;
