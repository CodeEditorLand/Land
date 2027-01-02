//! # Hosted::ExtensionCompatibility::Resolver::Request::Default: the default request using the host target platform

impl Default for super::Struct {
	fn default() -> Self {
		Self {
			Product_Version: String::new(),

			Product_Date: None,

			Host_Platform: Current_Target_Platform(),

			Extension_Platform: None,

			Granted_Proposals: Vec::new(),

			Requested_Proposals: Vec::new(),

			Installed_Extensions: Vec::new(),

			Builtin: false,

			Require_Engine: false,

			Check_Dependencies: false,
		}
	}
}

use crate::ExtensionCompatibility::TargetPlatform::Current_Target_Platform::Fn as Current_Target_Platform;
