//! # Identity::BuildInfo::Collect: normalize one input into one build info record

/// Normalize and validate one input into one build info record.
///
/// # Errors
///
/// Returns the name of the first empty required field (`product`, `version`,
/// `channel`, `commit`).
pub fn Fn(Input:&super::Input::BuildInfoInputRow) -> Result<super::Model::BuildInfoModelRow, String> {
	let Product = Required("product", &Input.Product)?;

	let Version = Required("version", &Input.Version)?;

	let Channel = Required("channel", &Input.Channel)?;

	let Commit = Required("commit", &Input.Commit)?;

	let Build_Date = Non_Empty(Input.Build_Date.as_deref())
		.unwrap_or_else(|| String::from("unknown"));

	let Build_Kind = Non_Empty(Input.Build_Kind.as_deref())
		.unwrap_or_else(|| String::from("product"));

	let Platform = Non_Empty(Input.Platform.as_deref()).unwrap_or_else(|| {
		format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
	});

	let mut Features:Vec<String> = Input
		.Features
		.iter()
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.collect();

	Features.sort();

	Features.dedup();

	Ok(super::Model::BuildInfoModelRow {
		Schema:super::Model::Schema_ID.to_string(),

		Product,

		Version,

		Channel,

		Commit,

		Build_Date,

		Build_Kind,

		Platform,

		Features,
	})
}

fn Required(Field:&str, Value:&str) -> Result<String, String> {
	let Trimmed = Value.trim();

	if Trimmed.is_empty() {
		return Err(format!("build info field `{Field}` is empty"));
	}

	Ok(Trimmed.to_string())
}

fn Non_Empty(Value:Option<&str>) -> Option<String> {
	Value.map(str::trim).filter(|Each| !Each.is_empty()).map(str::to_string)
}
