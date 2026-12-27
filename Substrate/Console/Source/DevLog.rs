//! # DevLog: the shared Console development log
//!
//! ## Contract
//!
//! - `Filter::IsEnabled::Fn(<Tag>)` MUST be true only when `Trace` names
//!   `<Tag>`, `all`, or `short`; an unset or empty `Trace` MUST keep the log
//!   silent.
//! - `Filter::ShortModeMutedTags::Const` is the firehose-verbose tag family
//!   that `Trace=short` keeps muted for embedders that opt into the mute list.
//! - `Filter::IsShort::Fn()` MUST be true when `Trace` contains `short`; short
//!   mode MUST alias the app-data prefix to `$APP` and collapse consecutive
//!   identical lines into one line plus a `(xN)` tail.
//! - `Write::Fn::Fn(<Tag>, <Message>)` MUST print `[DEV:<TAG>] <message>` to
//!   standard error and nothing when the tag is not enabled.
//! - Console writes are best-effort: a closed or broken standard error pipe
//!   MUST NOT panic or abort the host process (mechanism: ignored
//!   `std::io::Write::write_fmt` result in `Write::Fn` and
//!   `Write::FlushDedup`).
//! - `Write::dev_log!(<Tag>, ...)` MUST compile to a guarded `format!` that
//!   runs only when the tag is enabled.
//!
//! ## Limits
//!
//! - Standard error only; an embedder that wants routing keeps its own sink.
//! - The environment is sampled once per process: `Trace` changes after the
//!   first read are not observed.
//! - Spans go through `Telemetry::Span`; this module owns text logs alone.
//! - Deduplication covers consecutive identical lines, not a windowed count.

pub mod State;

pub mod Path;

pub mod Filter;

pub mod Write;
