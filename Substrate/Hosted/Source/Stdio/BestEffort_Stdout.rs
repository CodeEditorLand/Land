//! # Hosted::BestEffort_Stdout: best-effort standard output write macro

/// Best-effort standard output write; a closed or broken pipe is ignored.
///
/// Expands to `Hosted::Stdio::Stdout::Fn(std::format_args!(...))`.
#[macro_export]
macro_rules! BestEffort_Stdout {

	($($Argument:tt)*) => {{
		let _ =
			$crate::Stdio::Stdout::Fn(::std::format_args!($($Argument)*));
	}};
}
