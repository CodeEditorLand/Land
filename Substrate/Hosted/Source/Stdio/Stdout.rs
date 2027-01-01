//! # Hosted::Stdio::Stdout: best-effort standard output write

/// Write `Arguments` to standard output without panicking when the pipe is
/// closed. Returns whether the write succeeded.
pub fn Fn(Arguments: std::fmt::Arguments<'_>) -> bool {
	std::io::Write::write_fmt(&mut std::io::stdout(), Arguments).is_ok()
}
