//! # Tabular::Test::Descriptor::Support::Count

use std::path::Path;
use redb::TableHandle;
use Tabular::Record::Descriptor::{Key_Mode::Enum as Key_Mode, Struct as Descriptor};

use crate::Support::IDs::Fn as IDs;
use crate::Support::Rows::Fn as Rows;
use crate::Support::Eval::Fn as Eval;
use crate::Support::Consistent::Fn as Consistent;
use crate::Support::Fixture::Fn as Fixture;

pub fn Fn(_:&Path) -> Result<usize, String> { Ok(1) }
