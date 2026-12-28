//! # Hosted::FactScan::Version: the collector version every key carries
//!
//! ## Contract
//!
//! - `Fn(Collector_Version, Package_Version) -> String`:
//!   `<Collector_Version>|<Package_Version>|<executable size>:<executable mtime
//!   nanos>`.
//! - `MUST` include the running executable's size and modification time so a
//!   rebuilt binary (any collector, parser or facade change compiled into it)
//!   automatically stops matching records written by an older build.
//! - The explicit `Collector_Version` stays as the lever for changes that do
//!   not rebuild the binary (for example a changed cache layout or an
//!   externally supplied configuration).
//!
//! ## Limits
//!
//! - A binary copied with its modification time and size preserved keeps the
//!   same stamp; bump `Collector_Version` in that case.
//! - When the executable metadata cannot be read the stamp is `unknown`; the
//!   explicit `Collector_Version` and package version still apply.
//! - Debug and release binaries have different stamps, so alternating builds
//!   keep two record generations (the bounded prune reclaims the older one).

/// The collector version, package version and running executable stamp.
pub fn Fn(Collector_Version:&str, Package_Version:&str) -> String {

	let Stamp = std::env::current_exe()
		.ok()
		.and_then(|Path| std::fs::metadata(Path).ok())
		.and_then(|Meta| {
			let Modified = Meta
				.modified()
				.ok()?
				.duration_since(std::time::UNIX_EPOCH)
				.ok()?
				.as_nanos();

			Some(format!("{}:{Modified}", Meta.len()))
		})
		.unwrap_or_else(|| String::from("unknown"));

	format!("{Collector_Version}|{Package_Version}|{Stamp}")
}
