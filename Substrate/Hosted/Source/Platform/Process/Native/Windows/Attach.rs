//! # Hosted::Platform::Process::Native::Windows::Attach: create, configure and assign a job object to a PID
//!
//! ## Contract
//!
//! - `Fn(PID, &Limits) -> Result<usize, String>`: creates an unnamed Job
//!   Object, sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` plus the optional
//!   `Ownership::Limits` restrictions: `JOB_OBJECT_LIMIT_PROCESS_MEMORY` and
//!   `JOB_OBJECT_LIMIT_JOB_MEMORY` with both byte limits when `Memory_Bytes` is
//!   set, `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION` when
//!   `Die_On_Unhandled_Exception` is set, and hard CPU rate control
//!   (`JobObjectCpuRateControlInformation`, `ControlFlags` `ENABLE |
//!   HARD_CAP`) when `CPU_Rate` is set. Breakaway flags are never set. `PID`
//!   is opened with `PROCESS_SET_QUOTA | PROCESS_TERMINATE` and assigned to the
//!   job; the owned job handle is returned.
//! - `MUST` fail closed: a failed create, configure, CPU-rate or assign call
//!   closes the job handle before returning the error naming the failed call
//!   and Windows error.

/// Creates, configures and assigns a job object to `PID`, applying `Limits`.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(
	PID: u32,

	Limits: &crate::Platform::Process::Ownership::Limits::Struct,
) -> Result<usize, String> {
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

	let mut LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;

	let (ProcessMemoryLimit, JobMemoryLimit) = match Limits.Memory_Bytes {
		Some(Bytes) => {
			LimitFlags |=
				JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_JOB_MEMORY;

			(Bytes, Bytes)
		},

		None => (0, 0),
	};

	if Limits.Die_On_Unhandled_Exception {
		LimitFlags |= JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
	}

	let Extended = Job_Extended_Limit_Information {
		BasicLimitInformation: Job_Basic_Limit_Information {
			LimitFlags,

			..Default::default()
		},

		ProcessMemoryLimit,

		JobMemoryLimit,

		..Default::default()
	};

	// SAFETY: `Extended` is a valid JOBOBJECT_EXTENDED_LIMIT_INFORMATION that
	// outlives the call; the class constant is
	// JobObjectExtendedLimitInformation.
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

	if let Some(CPURate) = Limits.CPU_Rate {
		let CPU = Job_CPU_Rate_Control_Information {
			ControlFlags: JOB_OBJECT_CPU_RATE_CONTROL_ENABLE
				| JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP,

			CPURate,
		};

		// SAFETY: `CPU` is a valid JOBOBJECT_CPU_RATE_CONTROL_INFORMATION that
		// outlives the call; the class constant is
		// JobObjectCpuRateControlInformation.
		let Rate = unsafe {
			SetInformationJobObject(
				Raw,
				JOB_OBJECT_CPU_RATE_CONTROL_INFORMATION_CLASS,
				(&CPU as *const Job_CPU_Rate_Control_Information).cast(),
				std::mem::size_of::<Job_CPU_Rate_Control_Information>() as u32,
			)
		};

		if Rate == 0 {
			let Error = Last_Error();

			Close_Handle(Job);

			return Err(format!(
				"SetInformationJobObject(cpu rate control) failed with \
				 Windows error {Error}"
			));
		}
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

	let Assign_Error = if Assigned == 0 { Some(Last_Error()) } else { None };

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

use crate::Platform::Process::Native::Windows::{
	Close_Handle::Fn as Close_Handle,
	Constants::{
		JOB_OBJECT_CPU_RATE_CONTROL_ENABLE::Const as JOB_OBJECT_CPU_RATE_CONTROL_ENABLE,
		JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP::Const as JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP,
		JOB_OBJECT_CPU_RATE_CONTROL_INFORMATION_CLASS::Const as JOB_OBJECT_CPU_RATE_CONTROL_INFORMATION_CLASS,
		JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS::Const as JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
		JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION::Const as JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION,
		JOB_OBJECT_LIMIT_JOB_MEMORY::Const as JOB_OBJECT_LIMIT_JOB_MEMORY,
		JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE::Const as JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
		JOB_OBJECT_LIMIT_PROCESS_MEMORY::Const as JOB_OBJECT_LIMIT_PROCESS_MEMORY,
		PROCESS_SET_QUOTA::Const as PROCESS_SET_QUOTA,
		PROCESS_TERMINATE::Const as PROCESS_TERMINATE,
	},
	Kernel32::{
		AssignProcessToJobObject,
		CloseHandle,
		CreateJobObjectW,
		OpenProcess,
		SetInformationJobObject,
	},
	Last_Error::Fn as Last_Error,
	Types::{
		Job_Basic_Limit_Information::Struct as Job_Basic_Limit_Information,
		Job_CPU_Rate_Control_Information::Struct as Job_CPU_Rate_Control_Information,
		Job_Extended_Limit_Information::Struct as Job_Extended_Limit_Information,
	},
};
