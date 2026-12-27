//! # Hosted::BestEffort_Stderr: best-effort standard error write macro

/// Best-effort standard error write; a closed or broken pipe is ignored.
///
/// Expands to `Hosted::Stdio::Stderr::Fn(std::format_args!(...))`.
#[macro_export]
macro_rules! BestEffort_Stderr {

	($($Argument:tt)*) => {{
		let _ =
			$crate::Stdio::Stderr::Fn(::std::format_args!($($Argument)*));
	}};
}
