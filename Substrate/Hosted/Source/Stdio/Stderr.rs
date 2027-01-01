//! # Hosted::Stdio::Stderr: best-effort standard error write

/// Write `Arguments` to standard error without panicking when the pipe is
/// closed. Returns whether the write succeeded.
pub fn Fn(Arguments: std::fmt::Arguments<'_>) -> bool {
	std::io::Write::write_fmt(&mut std::io::stderr(), Arguments).is_ok()
}
