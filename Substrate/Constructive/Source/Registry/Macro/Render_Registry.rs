//! # Constructive::Registry::Macro::Render_Registry: declare expanded and template renderers

/// Declare the expanded and template renderers for one registry: read
/// `$Family` rows from `Knowledge`, render the expanded text with
/// `$Expanded_Emit` (written into `Target`) and the unexpanded store+walker
/// with `$Template_Emit` (written into `Generated/`).
macro_rules! Render_Registry {

	(
		$Expanded:ident,

		$Template:ident,

		$Family:ident $(:: $Family_Sub:ident)*,

		$Expanded_Emit:ident,

		$Template_Emit:ident
	) => {
		fn $Expanded(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)*::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Build::Emit::$Expanded_Emit(&Rows)
		}

		fn $Template(Knowledge:&std::path::Path) -> Result<String, String> {
			let Rows = if Knowledge.is_file() {
				Store::$Family $(:: $Family_Sub)*::Read(Knowledge)?
			} else {
				Vec::new()
			};

			Store::Build::Emit::$Template_Emit(&Rows)
		}
	};
}
