//! # Hosted::Platform::Process::Verify::Expected: the verified-owner description used to classify a listener candidate

/// The verified-owner description used to classify a listener candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Required executable basename (for example `node.exe`).
	pub Image: String,

	/// Command-line fragments that must all occur in the observed command
	/// line.
	pub Command_Line_Fragments: Vec<String>,

	/// Candidate creation time (epoch milliseconds) must be strictly below
	/// this bound. Callers pass `Native::Current_Created_At::Fn()` of the host
	/// process.
	pub Created_Before: u64,
}
