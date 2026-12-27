//! # DevLog::Write::dev_log: the guarded development-log macro

/// Tag-gated development log; silent unless `Trace` names the tag.
///
/// In short mode the message is aliased and consecutive identical lines are
/// collapsed. The body is guarded so a disabled tag formats nothing, and is
/// compiled only in debug builds (`#[cfg(debug_assertions)]`), so a release
/// build carries no format string, tag lookup or call for a dev-log site.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(debug_assertions)]
		{
			if $crate::DevLog::Filter::IsEnabled::Fn($Tag) {
				$crate::DevLog::Write::Fn::Fn($Tag, &format!($($Argument)*));
			}
		}
	}};
}
