//! # Syntactic::TypeScript::Validate: the tsrs type-check gate for TypeScript
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Fast>, <SkipLibCheck>) -> Result<Report, String>`:
//!   type-checks a script file or a project directory in-process through the
//!   vendored `tsrs` crates.
//! - `Text(<Source>, <Path>, <Fast>, <SkipLibCheck>) -> Result<Report,
//!   String>`: type-checks `Source` as if it were the file at `Path`,
//!   overlaying the text in memory through `wrapvfs` with no disk write; the
//!   overlay also reports the virtual file as existing, so a generated file can
//!   be checked before it is written.
//! - `Gate(<Label>, <Source>, <Path>) -> Result<(), String>`: the one
//!   validation step every TypeScript generator and write path calls; it runs
//!   the shared in-memory overlay with `--noEmit`, `--skipLibCheck` and the
//!   explicit `esnext` target/module, `bundler` resolution and `preserve` JSX
//!   options (a minimal virtual compiler option set, no tsconfig read), filters
//!   the diagnostics to the generated file and refuses any structured error
//!   diagnostic with the label, code, path, line, column and message.
//! - `Counts(<Source>, <Path>) -> Option<BBTreeMap<String, usize>>`: error
//!   codes and their counts, or `None` when the checker cannot run; the
//!   `Eliminate`/`Codegen` validator and `Maintain::TypeCheck::Counts`
//!   re-export this one function.
//! - `MUST` collect diagnostics from the compiler's structured
//!   `diagnostic_sink`, never by parsing printed output (mechanism:
//!   `Capture::diagnostic_sink`).
//! - Refuses a directory without `tsconfig.json`: `Arguments` returns `Err`
//!   (mechanism: `Result`).
//! - Refuses a process per run: the compiler runs in-process over `Capture`,
//!   which buffers writes and reports a non-TTY output (mechanism: `System`
//!   impl).
//! - `MUST` be the one tsrs bootstrap and session for the repository:
//!   `Maintain` re-exports these functions instead of opening a second compiler
//!   system (mechanism: `pub use` in `Maintain::TypeCheck`).
//!
//! ## Limits
//!
//! - Does not write files: every entry point passes `--noEmit`, and `Text`
//!   overlays the source in memory.
//! - Does not spawn a `tsrs` process; `Capture::spawn` delegates only to the
//!   compiler's own `spawn_process` for child programs.
//! - `Text` leaks its wrapped filesystem with `Box::leak` for the process
//!   lifetime.
//! - Does not print the compiler's output; it returns it in `Report::Output`.
//! - `Gate` uses a virtual path when the caller has no target path; a module
//!   with imports must pass its real target path so resolution reaches the
//!   sibling files.
//! - `Gate` does not synthesize ambient declarations for external types; a
//!   generated file that names an undeclared external type is refused with
//!   `TS2304`/`TS2307` unless the caller supplies the declarations or the
//!   project overlay resolves them.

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

/// Serializes compiler runs: tsrs keeps process-wide state (fast mode, checker
/// history), so two generated-file checks must not overlap in one process.
static COMPILER_LOCK:Mutex<()> = Mutex::new(());

/// One diagnostic reported by `tsrs`.
#[derive(Debug, Clone)]
pub struct Diagnostic {
	/// The file the diagnostic points at.
	pub Path:String,

	/// One-based line.
	pub Line:usize,

	/// One-based column.
	pub Column:usize,

	/// The diagnostic code, `TS` followed by digits.
	pub Code:String,

	/// `error`, `warning`, `suggestion` or `message`.
	pub Severity:String,

	/// The diagnostic text.
	pub Message:String,
}

/// What one check reported.
#[derive(Debug, Clone, Default)]
pub struct Report {
	/// Every diagnostic, in compiler order.
	pub Diagnostics:Vec<Diagnostic>,

	/// How many diagnostics are errors.
	pub Errors:usize,

	/// How many diagnostics are warnings.
	pub Warnings:usize,

	/// The compiler's exit status as an `i32`.
	pub Status:i32,

	/// The compiler's text output (warnings, notes; the sink owns
	/// diagnostics).
	pub Output:String,
}

/// A `System` that keeps everything the compiler writes in a buffer and
/// receives every diagnostic through the compiler's structured sink.
struct Capture {
	/// The accumulated writes from `write` and `write_error`.
	Buffer:Arc<Mutex<String>>,

	/// The diagnostics collected by the sink, in arrival order.
	Diagnostics:Arc<Mutex<Vec<Diagnostic>>>,

	/// The structured sink handed to the compiler.
	Sink:Box<dyn Fn(P<Compiler_Diagnostic>) + Sync>,

	/// The virtual filesystem the compiler reads through.
	FS:Arc<dyn FS>,

	/// The bundled default library path reported to the compiler.
	Library:String,

	/// The working directory reported to the compiler.
	Cwd:String,

	/// When this capture system was created, for `since_start`.
	Start:Instant,
}

impl Capture {
	/// Build the capture system for one compiler run in `Cwd` over `FS`.
	fn New(Cwd:String, FS:Arc<dyn FS>) -> Self {
		let Diagnostics:Arc<Mutex<Vec<Diagnostic>>> =
			Arc::new(Mutex::new(Vec::new()));

		let Collected = Arc::clone(&Diagnostics);

		Self {
			Buffer:Arc::new(Mutex::new(String::new())),

			Cwd,

			Diagnostics,

			FS,

			Library:bundled::default_lib_path(),

			Sink:Box::new(move |Each:P<Compiler_Diagnostic>| {
				match Collected.lock() {
					Ok(mut List) => List.push(Convert(&Each)),

					Err(_) => {},
				}
			}),

			Start:Instant::now(),
		}
	}
}

impl System for Capture {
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

/// Turn one structured compiler diagnostic into a report row.
fn Convert(Each:&Compiler_Diagnostic) -> Diagnostic {
	let Severity = match Each.category() {
		Category::Error => "error",

		Category::Warning => "warning",

		Category::Suggestion => "suggestion",

		Category::Message => "message",
	};

	let (Path, Line, Column) = match Each.file() {
		Some(File) => {
			let Limit = u32::try_from(File.text().len()).unwrap_or(u32::MAX);

			let (Line, Character) =
				tsrs_scanner::get_ecma_line_and_utf16_character_of_position(
					&*File,
					Each.pos().unwrap_or(0).min(Limit),
				);

			(File.file_name().to_string(), Line + 1, Character as usize + 1)
		},

		None => (String::new(), 0, 0),
	};

	Diagnostic {
		Code:format!("TS{}", Each.code()),

		Column,

		Line,

		Message:Each.localize(),

		Path,

		Severity:Severity.to_string(),
	}
}

/// Type-check a script file or a project directory in-process.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read, or when `Path` is
/// a directory without `tsconfig.json`.
pub fn Fn(Path:&Path, Fast:bool, SkipLibCheck:bool) -> Result<Report, String> {
	Ok(Execute(Arguments(Path, Fast, SkipLibCheck)?, Current()?, {
		let Eliminated:Arc<dyn FS> = Arc::new(bundled::wrap_fs(osvfs::fs()));

		Eliminated
	}))
}

/// Type-check a script text as if it were the file at `Path`, in memory: the
/// text is overlaid on the filesystem through `wrapvfs`, so no file is
/// written. The overlay also reports the path as existing, so a generated file
/// that has not been written yet can be checked.
///
/// # Errors
///
/// Returns `Err` when the current directory cannot be read.
pub fn Text(
	Source:&str,

	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Report, String> {
	let mut Arguments = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
	];

	match Fast {
		true => Arguments.push("--fast".to_string()),

		false => {},
	}

	match SkipLibCheck {
		true => Arguments.push("--skipLibCheck".to_string()),

		false => {},
	}

	Arguments.push("--ignoreConfig".to_string());

	Run_Overlay(Source, Path, Arguments)
}

/// Type-check `Source` as if it were at `Path` over the shared overlay and
/// capture system, appending the overlay path to `Arguments`.
fn Run_Overlay(
	Source:&str,

	Path:&Path,

	mut Arguments:Vec<String>,
) -> Result<Report, String> {
	let Cwd = Current()?;

	let Absolute = match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => PathBuf::from(&Cwd).join(Path),
	};

	let Overlay = Normalise(&Absolute.display().to_string());

	let Canonical = std::fs::canonicalize(&Absolute)
		.map(|Each| Normalise(&Each.display().to_string()))
		.unwrap_or_default();

	let Parent = Absolute
		.parent()
		.map(|Each| Normalise(&Each.display().to_string()))
		.unwrap_or_default();

	let Inner:&'static dyn FS =
		Box::leak(Box::new(bundled::wrap_fs(osvfs::fs())));

	let Replacement = Source.to_string();

	let Size = Source.len() as i64;

	let Name = Absolute
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("Generated.ts")
		.to_string();

	let OverlayKey = Overlay.clone();

	let CanonicalKey = Canonical.clone();

	let Wrapped = wrapvfs::wrap(
		Inner,
		wrapvfs::Replacements {
			directory_exists:Some({
				let ParentKey = Parent.clone();

				Box::new(move |Name:&str| {
					(!ParentKey.is_empty() && Normalise(Name) == ParentKey)
						|| Inner.directory_exists(Name)
				})
			}),

			file_exists:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				Box::new(move |Name:&str| {
					let Clean = Normalise(Name);

					Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
						|| Inner.file_exists(Name)
				})
			}),

			read_file:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				let Replacement = Replacement.clone();

				Box::new(move |Name:&str| {
					let Clean = Normalise(Name);

					match Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
					{
						true => Some(Replacement.clone()),

						false => Inner.read_file(Name),
					}
				})
			}),

			stat:Some({
				let OverlayKey = OverlayKey.clone();

				let CanonicalKey = CanonicalKey.clone();

				let Name = Name.clone();

				Box::new(move |Name_At:&str| {
					let Clean = Normalise(Name_At);

					match Clean == OverlayKey
						|| (!CanonicalKey.is_empty() && Clean == CanonicalKey)
					{
						true => {
							match Inner.stat(Name_At) {
								Some(Info) => Some(Info),

								None => {
									Some(FileInfo {
										name:Name.clone(),

										size:Size,

										mode:FileMode::None,

										mod_time:None,
									})
								},
							}
						},

						false => Inner.stat(Name_At),
					}
				})
			}),

			..Default::default()
		},
	);

	Arguments.push(Overlay);

	Ok(Execute(Arguments, Cwd, Arc::new(Wrapped)))
}

/// The compiler arguments for `Path`.
fn Arguments(
	Path:&Path,

	Fast:bool,

	SkipLibCheck:bool,
) -> Result<Vec<String>, String> {
	let mut Arguments:Vec<String> = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
	];

	match Fast {
		true => Arguments.push("--fast".to_string()),

		false => {},
	}

	match SkipLibCheck {
		true => Arguments.push("--skipLibCheck".to_string()),

		false => {},
	}

	match Path.is_dir() {
		true => {
			match Path.join("tsconfig.json").is_file() {
				true => {
					Arguments.push("-p".to_string());

					Arguments.push(Path.display().to_string());
				},

				false => {
					return Err(format!(
						"{}: a directory needs a tsconfig.json (-p)",
						Path.display()
					));
				},
			}
		},

		false => {
			Arguments.push("--ignoreConfig".to_string());

			Arguments.push(Path.display().to_string());
		},
	}

	Ok(Arguments)
}

/// The working directory as a string.
fn Current() -> Result<String, String> {
	Ok(std::env::current_dir()
		.map_err(|Cause| format!("current directory unreadable: {Cause}"))?
		.display()
		.to_string())
}

/// Run the compiler once over `Arguments` and collect its report.
fn Execute(Arguments:Vec<String>, Cwd:String, FS:Arc<dyn FS>) -> Report {
	let _Guard = COMPILER_LOCK.lock().unwrap_or_else(|Each| Each.into_inner());

	let Sys:&'static Capture = Box::leak(Box::new(Capture::New(Cwd, FS)));

	let Context = tsrs_core::context::Context::default();

	let Outcome = execute::command_line(&Context, Sys, Arguments);

	let mut Report = Report {
		Diagnostics:match Sys.Diagnostics.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => Vec::new(),
		},

		Output:match Sys.Buffer.lock() {
			Ok(Each) => Each.clone(),

			Err(_) => String::new(),
		},

		Status:Outcome.status as i32,

		..Report::default()
	};

	for Each in &Report.Diagnostics {
		match Each.Severity.as_str() {
			"error" => Report.Errors += 1,

			"warning" => Report.Warnings += 1,

			_ => {},
		}
	}

	Report
}

/// Normalise a path the way the compiler's VFS keys it: forward slashes and
/// no leading `./`.
fn Normalise(Path:&str) -> String {
	let mut Out = Path.replace('\\', "/");

	while Out.starts_with("./") {
		Out = Out[2..].to_string();
	}

	Out
}

/// Type-check one generated script and refuse every tsrs error with structured
/// diagnostics filtered to the generated file.
///
/// # Errors
///
/// Returns `Err` with the label and every structured error diagnostic for the
/// generated file when the compiler reports an error or a non-success status,
/// and when the checker cannot run.
pub fn Gate(Label:&str, Source:&str, Path:&Path) -> Result<(), String> {
	let Arguments = vec![
		"--noEmit".to_string(),
		"--pretty".to_string(),
		"false".to_string(),
		"--skipLibCheck".to_string(),
		"--target".to_string(),
		"esnext".to_string(),
		"--module".to_string(),
		"esnext".to_string(),
		"--moduleResolution".to_string(),
		"bundler".to_string(),
		"--jsx".to_string(),
		"preserve".to_string(),
		"--ignoreConfig".to_string(),
	];

	let Report = Run_Overlay(Source, Path, Arguments)
		.map_err(|Cause| format!("{Label}: tsrs type-check failed: {Cause}"))?;

	let Name = Path
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or_default()
		.to_string();

	let Failures:Vec<String> = Report
		.Diagnostics
		.iter()
		.filter(|Each| {
			Each.Severity == "error"
				&& (Each.Path.is_empty()
					|| Each.Path == Name
					|| Path::new(&Each.Path)
						.file_name()
						.and_then(|Each| Each.to_str())
						== Some(Name.as_str()))
		})
		.map(|Each| {
			format!(
				"{} {}:{}:{}: {}",
				Each.Code, Each.Path, Each.Line, Each.Column, Each.Message
			)
		})
		.collect();

	if Failures.is_empty() && Report.Status == 0 {
		return Ok(());
	}

	if Failures.is_empty() {
		let Output = Report.Output.trim();

		let Detail = match Output.is_empty() {
			true => String::new(),

			false => format!(": {Output}"),
		};

		return Err(format!(
			"{Label}: tsrs type-check failed: status {} with {} error(s) \
			 outside `{Name}`{Detail}",
			Report.Status, Report.Errors
		));
	}

	Err(format!(
		"{Label}: tsrs type-check failed: {} error(s): {}",
		Failures.len(),
		Failures.join("; ")
	))
}

/// Error codes and their counts for one script text, or `None` when the
/// checker cannot run. The one validator both `CLI::Eliminate::Process::File`
/// and `Codegen::Eliminated` hand to the `Eliminate` library.
pub fn Counts(
	Source:&str,

	Path:&Path,
) -> Option<bbtree::unsync::BBTreeMap<String, usize>> {
	match Text(Source, Path, false, true) {
		Ok(Report) => {
			let mut Counts = bbtree::unsync::BBTreeMap::new();

			for Each in &Report.Diagnostics {
				match Each.Severity.as_str() {
					"error" => {
						*Counts.entry(Each.Code.clone()).or_insert(0usize) += 1;
					},

					_ => {},
				}
			}

			Some(Counts)
		},

		Err(_) => None,
	}
}
