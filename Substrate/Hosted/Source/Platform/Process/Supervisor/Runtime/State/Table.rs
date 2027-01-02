//! # Hosted::Platform::Process::Supervisor::Runtime::State::Table: process-wide named supervisor table

/// Process-wide named supervisor table.
pub(in crate::Platform::Process::Supervisor::Runtime) static Const: LazyLock<
	Mutex<BBTreeMap<String, Arc<super::Supervisor_Inner::Struct>>>,
> = LazyLock::new(|| Mutex::new(BBTreeMap::new()));

use std::sync::{Arc, LazyLock, Mutex};

use bbtree::unsync::BBTreeMap;
