//! # Syntactic::TypeScript::Parse::Diagnostic: one structured OXC diagnostic

/// One OXC parse diagnostic with its source span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The diagnostic message.
	pub Message:String,

	/// `error` or `warning`.
	pub Severity:String,

	/// The optional OXC code.
	pub Code:Option<String>,

	/// The first label's start byte, or `0` when unlabelled.
	pub Start:usize,

	/// The first label's end byte, or `0` when unlabelled.
	pub End:usize,

	/// The optional help text.
	pub Help:Option<String>,
}
