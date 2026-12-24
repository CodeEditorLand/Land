//! # Composite::Foundation::Native::Double::Empty_Environment::ImplEnvironment: Environment for Empty_Environment

use super::Struct as Empty_Environment;
use crate::Foundation::Native::Contract::Environment::Trait as Environment;

impl Environment for Empty_Environment {
	fn Get(&self, _Key:&str) -> Option<String> { None }
}
