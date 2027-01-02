//! # Hosted::Test::Behavior::Platform::Constants_Follow_The_Compile_Target: constants follow the compile target

#[test]
fn Fn() {
	assert_eq!(OS, std::env::consts::OS);

	assert_eq!(Arch, std::env::consts::ARCH);

	assert_eq!(Is_Windows, cfg!(windows));

	assert_eq!(Is_MacOS, cfg!(target_os = "macos"));

	assert_eq!(Is_Linux, cfg!(target_os = "linux"));

	assert_eq!(Path_List_Separator, if cfg!(windows) { ';' } else { ':' });

	assert_eq!(Exe_Suffix, if cfg!(windows) { ".exe" } else { "" });

	assert_eq!(Is_Windows, Exe_Suffix == ".exe");

	assert_eq!(Is_Windows, Path_List_Separator == ';');
}

use Hosted::Platform::{
	Arch::Const as Arch,
	Exe_Suffix::Const as Exe_Suffix,
	Is_Linux::Const as Is_Linux,
	Is_MacOS::Const as Is_MacOS,
	Is_Windows::Const as Is_Windows,
	OS::Const as OS,
	Path_List_Separator::Const as Path_List_Separator,
};
