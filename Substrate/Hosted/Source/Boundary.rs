//! # Hosted::Boundary: one strict JSON boundary runtime for encode, decode and record checks
//!
//! ## Contract
//!
//! - `Limit::Default()` returns the shared bounds: 8 MiB JSON text, depth 64,
//!   100 000 nodes, 1 MiB strings, 65 536 array items, 4096 object keys,
//!   forbidden keys `__proto__`, `constructor`, `prototype`, and
//!   `UnknownFieldPolicy::Reject`.
//! - `Decode::Fn(Text, Limit) -> Result<serde_json::Value, BoundaryError>`:
//!   checks the UTF-8 byte cap, parses with `serde_json`, then validates depth,
//!   node count, string/array/object caps, finite numbers and forbidden keys.
//! - `Encode::Fn(Value, Limit) -> Result<String, BoundaryError>`: validates the
//!   value with `Check::Fn`, renders compact JSON and re-checks the byte cap.
//! - `Check::Fn(Value, Limit)` is the iterative validator over an already
//!   parsed `serde_json::Value`; `Check::Text(Text, Limit)` checks only the
//!   byte cap.
//! - `Record::Fn(Value, Path, Allowed, Limit)` requires a JSON object and
//!   applies the unknown-field policy; forbidden keys are refused even when
//!   listed in `Allowed`.
//! - `Scan::Fn(Text, Tokens)` reports raw JSON parse/stringify/serialize tokens
//!   outside the shared runtime, skipping `//` comments and lines carrying the
//!   `boundary-runtime` allow marker.
//! - `Descriptor::BoundaryDescriptor = Carrier::Boundary` is the one canonical
//!   opt-in crossing descriptor row (`Container<BoundarySubject>` over the
//!   domain-neutral `Carrier` core); `Descriptor::{Decode, Encode, Check,
//!   Check_Text, Record}` delegate to the shared leaves with the canonical
//!   boundary row and the runtime limit/allowed-field mechanism parameters.
//! - Every failure is a typed `BoundaryError { Code, Path, Message }` with a
//!   stable `ErrorCode`; no leaf panics on hostile input.
//!
//! ## Limits
//!
//! - Rust `serde_json::Map` cannot assign a prototype, so the prototype guard
//!   is a key-policy check here, not a runtime mutation guard; the TypeScript
//!   twin additionally clones into own data properties.
//! - `serde_json`'s default recursion limit (128) applies during parsing;
//!   `MaxDepth` above that is bounded by the parser, never by extra stack.
//! - `Scan` is a line-oriented token check, not an AST parse: a token inside a
//!   string literal on a code line is reported, and `//` inside a string
//!   truncates that line's scan.
//! - `UnknownFieldPolicy::Allow` keeps unknown fields; there is no strip mode
//!   because callers borrow the parsed object.

pub mod Check;

pub mod Decode;

pub mod Descriptor;

pub mod Encode;

pub mod Error;

pub mod Limit;

pub mod Record;

pub mod Scan;

pub use Descriptor::{BoundaryDescriptor, BoundaryNotice};
