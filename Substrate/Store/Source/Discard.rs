//! # LibraryStore::Discard: typed null acknowledgements and the silent-null scan
//!
//! ## Contract
//!
//! - `Reason` MUST name why a handler intentionally answers `null`;
//!   `Ack(Reason)` is the only intentional null acknowledgement.
//! - `Unhandled(Command)` MUST return an error for a channel method no handler
//!   serves; it MUST NOT answer `null`.
//! - `Routed(Outcome, Command)` MUST pass a handler result through and turn a
//!   missing route (`None`) into `Unhandled(Command)`.
//! - `Scan_Source(Source)` MUST count raw `Ok(Value::Null)` / `Ok(json!(null))`
//!   expressions (`Silent`) and `Discard::Ack` calls (`Typed`) from the Rust
//!   AST; comments and string literals are not facts.
//! - Refuses malformed Rust source with an error (mechanism: `Result` from
//!   `syn::parse_file`).
//!
//! ## Limits
//!
//! - The scan counts exact null-return forms used by the IPC dispatch table; it
//!   does not prove a handler's reason is semantically true.
//! - Reason text is static metadata; `Ack` does not log it.
//! - Macro bodies are token-scanned because `syn` does not parse `macro_rules!`
//!   arms as expressions.
//!
//! ## Test harness
//!
//! `Test/Discard.rs` proves `Ack` answers `null`, `Unhandled` and `Routed`
//! refuse an absent handler, and `Scan_Source` counts raw nulls versus typed
//! acks while ignoring comments.

use serde_json::Value;

use syn::visit::{self, Visit};

/// Why an IPC handler intentionally answers `null`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reason(&'static str);

impl Reason {

	/// Builds a reason from static text.
	pub const fn New(Text:&'static str) -> Self { Self(Text) }

	/// Returns the reason text.
	pub const fn As_Str(self) -> &'static str { self.0 }
}

/// A typed intentional null acknowledgement.
///
/// The handler accepted the call and has no value to return; the reason is
/// carried by the call site so a scan can distinguish it from a swallowed
/// failure.
pub fn Ack(_Reason:Reason) -> Result<Value, String> { Ok(Value::Null) }

/// A typed intentional null acknowledgement for a handler whose error type is
/// not `String`.
///
/// Same contract as `Ack` with the error type chosen by the caller (for
/// example `Error_Common::Enum`); `E` is never constructed.
pub fn Ack_With<E>(_Reason:Reason) -> Result<Value, E> { Ok(Value::Null) }

/// Refuses a channel method no handler serves.
pub fn Unhandled(Command:&str) -> Result<Value, String> {

	Err(format!("IPC channel registered but unimplemented: {}", Command))
}

/// Resolves a router's optional outcome; `None` is an explicit unhandled error.
pub fn Routed(
	Outcome:Option<Result<Value, String>>,

	Command:&str,
) -> Result<Value, String> {

	match Outcome {
		Some(Result) => Result,

		None => Unhandled(Command),
	}
}

/// Counts silent null returns versus typed null acknowledgements.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Scan {

	/// Raw `Ok(Value::Null)` / `Ok(json!(null))` expressions found in code.
	pub Silent:usize,

	/// `Discard::Ack` calls found in code.
	pub Typed:usize,
}

#[derive(Default)]
struct Counter {

	Silent:usize,

	Typed:usize,
}

fn Path_Ends(Path:&syn::Path, Tail:&[&str]) -> bool {

	let Count = Path.segments.len();

	if Count < Tail.len() {
		return false;
	}

	Path.segments
		.iter()
		.skip(Count - Tail.len())
		.zip(Tail.iter())
		.all(|(Segment, Name)| Segment.ident.to_string() == *Name)
}

fn Is_Null_Value(Expr:&syn::Expr) -> bool {

	match Expr {
		syn::Expr::Path(Path) => Path_Ends(&Path.path, &["Value", "Null"]),

		syn::Expr::Macro(Macro) => {
			Path_Ends(&Macro.mac.path, &["json"])

				&& Macro.mac.tokens.to_string().trim() == "null"
		},

		_ => false,
	}
}

impl<'ast> Visit<'ast> for Counter {

	fn visit_expr(&mut self, Expr:&'ast syn::Expr) {
		if let syn::Expr::Call(Call) = Expr {
			if let syn::Expr::Path(Path) = Call.func.as_ref() {
				if Path_Ends(&Path.path, &["Discard", "Ack"]) {
					self.Typed += 1;
				}

				if Path_Ends(&Path.path, &["Ok"])

					&& Call.args.len() == 1
					&& Call.args.first().is_some_and(Is_Null_Value)

				{
					self.Silent += 1;
				}
			}
		}

		visit::visit_expr(self, Expr);
	}

	fn visit_item_macro(&mut self, Item:&'ast syn::ItemMacro) {
		let Tokens:String = Item
			.mac
			.tokens
			.to_string()
			.chars()
			.filter(|C| !C.is_whitespace())
			.collect();

		self.Silent += Tokens.matches("Ok(Value::Null)").count();

		self.Silent += Tokens.matches("Ok(json!(null))").count();

		visit::visit_item_macro(self, Item);
	}
}

/// Counts silent null returns and typed null acks in Rust source.
pub fn Scan_Source(Source:&str) -> Result<Scan, String> {

	let File = syn::parse_file(Source)
		.map_err(|Error| format!("invalid Rust source: {}", Error))?;

	let mut Counter = Counter::default();

	Counter.visit_file(&File);

	Ok(Scan { Silent:Counter.Silent, Typed:Counter.Typed })
}
