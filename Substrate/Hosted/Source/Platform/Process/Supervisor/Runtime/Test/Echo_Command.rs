//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Echo_Command: echo command specification for both platforms

pub(super) fn Fn(Text: &str) -> crate::Process::Specification::Specification {
	#[cfg(windows)]
	{
		crate::Process::Specification::Specification::New("cmd")
			.With_Arguments(["/C", &format!("echo {Text}")])
	}

	#[cfg(not(windows))]
	{
		crate::Process::Specification::Specification::New("sh")
			.With_Arguments(["-c", &format!("echo {Text}")])
	}
}
