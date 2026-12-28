//! # Hosted::Stdio::Warn: best-effort warning line on standard error

/// Write `Arguments` followed by one newline to standard error without
/// panicking when the pipe is closed. Returns whether the write succeeded.
pub fn Fn(Arguments:std::fmt::Arguments<'_>) -> bool {

	crate::Stdio::Stderr::Fn(std::format_args!("{}\n", Arguments))
}
