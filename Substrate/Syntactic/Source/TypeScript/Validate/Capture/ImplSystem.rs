//! # Syntactic::TypeScript::Validate::Capture::ImplSystem: ImplSystem

impl System for super::Struct {
	fn fs(&self) -> Arc<dyn FS> { Arc::clone(&self.FS) }

	fn default_library_path(&self) -> &str { &self.Library }

	fn get_current_directory(&self) -> &str { &self.Cwd }

	fn write(&self, Text:&str) {
		match self.Buffer.lock() {
			Ok(mut Each) => Each.push_str(Text),

			Err(_) => {},
		}
	}

	fn write_error(&self, Text:&str) {
		match self.Buffer.lock() {
			Ok(mut Each) => Each.push_str(Text),

			Err(_) => {},
		}
	}

	fn flush(&self) {}

	fn write_output_is_tty(&self) -> bool { false }

	fn get_environment_variable(&self, Name:&str) -> Option<String> {
		std::env::var(Name).ok()
	}

	fn spawn(
		&self,

		Command:&[String],

		Dir:&str,

		Stderr:Option<Box<dyn Write + Send>>,
	) -> Result<ReadWriteCloser, String> {
		tsrs_contentmapper::spawn_process(Command, Dir, Stderr)
	}

	fn now(&self) -> Instant { Instant::now() }

	fn since_start(&self) -> Duration { self.Start.elapsed() }

	fn diagnostic_sink(
		&self,
	) -> Option<&(dyn Fn(P<Compiler_Diagnostic>) + Sync)> {
		Some(&*self.Sink)
	}
}

use std::{
	io::Write,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};
use tsrs_ast::Diagnostic as Compiler_Diagnostic;
use tsrs_core::P;
use tsrs_diagnostics::Category;
use tsrs_execute::{
	execute,
	tsc::{ReadWriteCloser, System},
};
use tsrs_vfs::{FS, FileInfo, FileMode, bundled, osvfs, wrapvfs};

use crate::TypeScript::Validate::Capture::Struct as Capture;
use crate::TypeScript::Validate::Fn::Fn as Fn;
use crate::TypeScript::Validate::Text::Fn as Text;
