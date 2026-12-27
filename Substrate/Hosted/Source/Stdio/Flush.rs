//! # Hosted::Stdio::Flush: best-effort standard output flush

/// Flush standard output without panicking when the pipe is closed. Returns
/// whether the flush succeeded.
pub fn Fn() -> bool {
	std::io::Write::flush(&mut std::io::stdout()).is_ok()
}
