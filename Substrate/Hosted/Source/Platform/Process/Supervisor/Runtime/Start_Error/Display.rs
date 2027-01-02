//! # Hosted::Platform::Process::Supervisor::Runtime::Start_Error::Display: human-readable start failure text

impl std::fmt::Display for super::Enum {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Spawn { Message, .. } => write!(Formatter, "{Message}"),

			Self::Stopping { Name } => {
				write!(Formatter, "supervised child {Name} is still stopping")
			},

			Self::Unavailable { Message } => write!(Formatter, "{Message}"),
		}
	}
}
