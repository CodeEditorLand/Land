//! # Hosted::Test::Behavior::Stdio::Writes_Report_Success_On_Open_Streams: `Stdout::Fn`, `Stderr::Fn`, `Flush::Fn` and `Warn::Fn` return `true` on open streams, and `BestEffort_Stdout!`/`BestEffort_Stderr!` expand to the matching
//!
//! ## Contract
//!
//! - `Stdout::Fn`, `Stderr::Fn`, `Flush::Fn` and `Warn::Fn` return `true` on
//!   open streams, and `BestEffort_Stdout!`/`BestEffort_Stderr!` expand to the
//!   matching best-effort write without a value.

#[test]
fn Fn() {
	assert!(Hosted::Stdio::Stdout::Fn(format_args!("hosted stdio stdout\n")));

	assert!(Hosted::Stdio::Stderr::Fn(format_args!("hosted stdio stderr\n")));

	assert!(Hosted::Stdio::Flush::Fn());

	assert!(Hosted::Stdio::Warn::Fn(format_args!("hosted stdio warning")));

	Hosted::BestEffort_Stdout!("hosted stdio macro stdout\n");

	Hosted::BestEffort_Stderr!("hosted stdio macro stderr\n");
}
