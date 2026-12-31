//! # Constructive::Registry::Contract::Registry_Render: a store-reading renderer

/// A renderer that reads the store and returns the generated text.
pub type ContractRegistry_Render = fn(&Path) -> Result<String, String>;

use std::path::Path;
