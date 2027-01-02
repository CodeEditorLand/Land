//! # Hosted::ExtensionCompatibility::TargetPlatform::Current_Target_Platform: the host platform in VS Code TargetPlatform spelling

/// The host platform in VS Code's `TargetPlatform` spelling.
pub fn Fn() -> String {
	let OS = match crate::Platform::OS::Const {
		"macos" => "darwin",

		"windows" => "win32",

		Other => Other,
	};

	let Arch = match crate::Platform::Arch::Const {
		"aarch64" => "arm64",

		"x86_64" => "x64",

		Other => Other,
	};

	format!("{OS}-{Arch}")
}
