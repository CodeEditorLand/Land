//! # DevLog::Write::dev_log: the guarded development-log macro

/// Tag-gated development log; silent unless `Trace` names the tag.
///
/// In short mode the message is aliased and consecutive identical lines are
/// collapsed. The body is guarded so a disabled tag formats nothing.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		if $crate::DevLog::Filter::IsEnabled::Fn($Tag) {
			$crate::DevLog::Write::Fn::Fn($Tag, &format!($($Argument)*));
		}
	};
}
