//! # DevLog: the shared Console development log
//!
//! ## Contract
//!
//! - `IsEnabled(<Tag>)` MUST be true only when `Trace` names `<Tag>`, `all`, or
//!   `short`; an unset or empty `Trace` MUST keep the log silent.
//! - `ShortModeMutedTags` is the firehose-verbose tag family that `Trace=short`
//!   keeps muted for embedders that opt into the mute list.
//! - `IsShort()` MUST be true when `Trace` contains `short`; short mode MUST
//!   alias the app-data prefix to `$APP` and collapse consecutive identical
//!   lines into one line plus a `(xN)` tail.
//! - `Fn(<Tag>, <Message>)` MUST print `[DEV:<TAG>] <message>` to standard
//!   error and nothing when the tag is not enabled.
//! - `dev_log!(<Tag>, ...)` MUST compile to a guarded `format!` that runs only
//!   when the tag is enabled.
//!
//! ## Limits
//!
//! - Standard error only; an embedder that wants routing keeps its own sink.
//! - The environment is sampled once per process: `Trace` changes after the
//!   first read are not observed.
//! - Spans go through `Telemetry::Span`; this module owns text logs alone.
//! - Deduplication covers consecutive identical lines, not a windowed count.

use std::sync::{Mutex, OnceLock};

/// Tags that `Trace=short` keeps muted: the firehose-verbose families an
/// embedder hides when it wants the short stream readable.
pub const ShortModeMutedTags:&[&str] = &[
	"grpc-verbose",

	"vfs-verbose",

	"fs-route",

	"tauri-invoke",

	"rpc-latency",

	"tree-latency",

	"nls",

	"fs-read",

	"preflight",

	"wsns",

	"storage-verbose",

	"config-prime",

	"cel-dispatch",

	"output-verbose",

	"command-register",

	"provider-register",

	"ext-scan-verbose",

	"channel-stub",

	"commands-verbose",

	"scheme-assets",

	"cocoon-stderr-verbose",

	"vscode-api-gap",
];

static TagCache:OnceLock<Vec<String>> = OnceLock::new();

static ShortMode:OnceLock<bool> = OnceLock::new();

static PrefixCache:OnceLock<Option<String>> = OnceLock::new();

/// The app-data prefix aliased to `$APP`, resolved once.
pub fn AppDataPrefix() -> &'static Option<String> {

	PrefixCache.get_or_init(Detect_AppDataPrefix)
}

fn Detect_AppDataPrefix() -> Option<String> {

	let Ok(Home) = std::env::var("HOME") else {
		return None;
	};

	let Base = format!("{}/Library/Application Support", Home);

	let Ok(Entries) = std::fs::read_dir(&Base) else {
		return None;
	};

	let mut Names:Vec<String> = Entries
		.flatten()
		.filter_map(|Entry| {
			let Name = Entry.file_name().to_string_lossy().to_string();

			(Name.starts_with("land.editor.") && Name.contains("mountain"))
				.then_some(Name)
		})
		.collect();

	Names.sort();

	Names.first().map(|Name| format!("{}/{}", Base, Name))
}

/// Replace the long app-data prefix with `$APP`.
pub fn AliasPath(Input:&str) -> String {

	match AppDataPrefix() {
		Some(Prefix) => Input.replace(Prefix.as_str(), "$APP"),

		None => Input.to_string(),
	}
}

/// Rolling dedup state for consecutive identical lines.
pub struct DedupState {

	/// The key (tag and message) of the last printed line.
	pub LastKey:String,

	/// How many times the current key has been collapsed.
	pub Count:u64,
}

/// Process-global dedup buffer.
pub static Dedup:Mutex<DedupState> =
	Mutex::new(DedupState { Count:0, LastKey:String::new() });

/// Flush the pending duplicate count when one is held.
pub fn FlushDedup() {

	match Dedup.lock() {
		Ok(mut State) => {
			if State.Count > 1 {
				eprintln!("  (x{})", State.Count);
			}

			State.LastKey.clear();

			State.Count = 0;
		},

		Err(_) => {},
	}
}

fn EnabledTags() -> &'static Vec<String> {

	TagCache.get_or_init(|| {
		match std::env::var("Trace") {
			Ok(Val) => {
				Val.split(',').map(|Each| Each.trim().to_lowercase()).collect()
			},

			Err(_) => vec![],
		}
	})
}

/// Whether `Trace=short` is active.
pub fn IsShort() -> bool {

	*ShortMode.get_or_init(|| EnabledTags().iter().any(|Each| Each == "short"))
}

/// Whether `Tag` is enabled through `Trace`.
pub fn IsEnabled(Tag:&str) -> bool {

	let Tags = EnabledTags();

	if Tags.is_empty() {
		return false;
	}

	let Lower = Tag.to_lowercase();

	Tags.iter()
		.any(|Each| Each == "all" || Each == "short" || Each == Lower.as_str())
}

/// Print one tagged message. Short mode aliases paths and collapses
/// consecutive identical lines; a disabled tag prints nothing.
pub fn Fn(Tag:&str, Message:&str) {

	if !IsEnabled(Tag) {
		return;
	}

	let TagUpper = Tag.to_uppercase();

	if IsShort() {
		let Aliased = AliasPath(Message);

		let Key = format!("{}:{}", TagUpper, Aliased);

		if match Dedup.lock() {
			Ok(mut State) => {
				if State.LastKey == Key {
					State.Count += 1;

					false
				} else {
					let PrevCount = State.Count;

					let HadPrev = !State.LastKey.is_empty();

					State.LastKey = Key;

					State.Count = 1;

					if HadPrev && PrevCount > 1 {
						eprintln!("  (x{})", PrevCount);
					}

					true
				}
			},

			Err(_) => true,
		} {
			eprintln!("[DEV:{}] {}", TagUpper, Aliased);
		}
	} else {
		eprintln!("[DEV:{}] {}", TagUpper, Message);
	}
}

/// Tag-gated development log; silent unless `Trace` names the tag.
///
/// In short mode the message is aliased and consecutive identical lines are
/// collapsed. The body is guarded so a disabled tag formats nothing.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		if $crate::DevLog::IsEnabled($Tag) {
			$crate::DevLog::Fn($Tag, &format!($($Argument)*));
		}
	};
}
