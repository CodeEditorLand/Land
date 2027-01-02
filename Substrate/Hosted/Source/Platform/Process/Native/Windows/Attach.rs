//! # Hosted::Platform::Process::Native::Windows::Attach: create, configure and assign a kill-on-close job object to a PID

/// Creates, configures and assigns a kill-on-close job object to `PID`.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Result<usize, String> {
	// SAFETY: null attributes and a null name request an unnamed job with
	// default security; the returned handle is owned by the caller.
	let Raw =
		unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };

	if Raw.is_null() {
		return Err(format!(
			"CreateJobObjectW failed with Windows error {}",
			Last_Error()
		));
	}

	let Job = Raw as usize;

	let Extended = Job_Extended_Limit_Information {
		BasicLimitInformation: Job_Basic_Limit_Information {
			LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,

			..Default::default()
		},

		..Default::default()
	};

	// SAFETY: `Extended` is a valid JOBOBJECT_EXTENDED_LIMIT_INFORMATION that
	// outlives the call; class 9 is JobObjectExtendedLimitInformation.
	let Configured = unsafe {
		SetInformationJobObject(
			Raw,
			JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
			(&Extended as *const Job_Extended_Limit_Information).cast(),
			std::mem::size_of::<Job_Extended_Limit_Information>() as u32,
		)
	};

	if Configured == 0 {
		let Error = Last_Error();

		Close_Handle(Job);

		return Err(format!(
			"SetInformationJobObject failed with Windows error {Error}"
		));
	}

	// PROCESS_SET_QUOTA and PROCESS_TERMINATE are the rights required by
	// AssignProcessToJobObject.
	let Process =
		unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, PID) };

	if Process.is_null() {
		let Error = Last_Error();

		Close_Handle(Job);

		return Err(format!(
			"OpenProcess({PID}) failed with Windows error {Error}"
		));
	}

	// SAFETY: both handles are valid for the duration of the call.
	let Assigned = unsafe { AssignProcessToJobObject(Raw, Process) };

	let Assign_Error =
		if Assigned == 0 { Some(Last_Error()) } else { None };

	// SAFETY: the process handle was opened above and is not used again.
	unsafe {
		CloseHandle(Process);
	}

	if let Some(Error) = Assign_Error {
		Close_Handle(Job);

		return Err(format!(
			"AssignProcessToJobObject({PID}) failed with Windows error {Error}"
		));
	}

	Ok(Job)
}

use crate::Platform::Process::Native::Windows::Close_Handle::Fn as Close_Handle;
use crate::Platform::Process::Native::Windows::Constants::{
	JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS::Const as JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
	JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE::Const as JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
	PROCESS_SET_QUOTA::Const as PROCESS_SET_QUOTA,
	PROCESS_TERMINATE::Const as PROCESS_TERMINATE,
};
use crate::Platform::Process::Native::Windows::Kernel32::{
	AssignProcessToJobObject,
	CloseHandle,
	CreateJobObjectW,
	OpenProcess,
	SetInformationJobObject,
};
use crate::Platform::Process::Native::Windows::Last_Error::Fn as Last_Error;
use crate::Platform::Process::Native::Windows::Types::{
	Job_Basic_Limit_Information::Struct as Job_Basic_Limit_Information,
	Job_Extended_Limit_Information::Struct as Job_Extended_Limit_Information,
};
