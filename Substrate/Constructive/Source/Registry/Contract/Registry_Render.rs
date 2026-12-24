//! # Constructive::Registry::Contract::Registry_Render: a store-reading renderer

use std::path::Path;

/// A renderer that reads the store and returns the generated text.
pub type Type = fn(&Path) -> Result<String, String>;
