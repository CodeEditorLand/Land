//! # DevLog::Filter::ShortModeMutedTags: the firehose-verbose tag family

/// Tags that `Trace=short` keeps muted: the firehose-verbose families an
/// embedder hides when it wants the short stream readable.
pub const Const:&[&str] = &[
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
