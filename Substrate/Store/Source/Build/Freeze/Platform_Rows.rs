//! # LibraryStore::Build::Freeze::Platform_Rows

/// The `platform.ts` exports a native desktop build proves: one `Platform`
/// freeze per flag, `true` for the host OS and `false` for the other arms.
pub(super) fn Fn(Variant:&str) -> Vec<Type> {
	let OS = std::env::consts::OS;

	let Mac = OS == "macos";

	let Windows = OS == "windows";

	let Linux = OS == "linux";

	let Flags:[(&str, bool); 11] = [
		("isWindows", Windows),
		("isMacintosh", Mac),
		("isLinux", Linux),
		("isLinuxSnap", false),
		("isChromeOS", false),
		("isNative", true),
		("isElectron", false),
		("isWeb", false),
		("isIOS", false),
		("isMobile", false),
		("isCI", false),
	];

	Flags
		.iter()
		.map(|(Key, Value)| {
			let mut Row = Type {
				Derivation:format!("platform.ts/host/{OS}"),

				Digest:String::new(),

				ID:format!("{Variant}/Platform/vs/base/common/platform/{Key}"),

				Key:Key.to_string(),

				Kind:"Platform".to_string(),

				Target:"vs/base/common/platform".to_string(),

				Value:Value.to_string(),

				Variant:Variant.to_string(),
			};

			Row.Digest = Digest_For::Fn(&Row);

			Row
		})
		.collect()
}

use super::*;
