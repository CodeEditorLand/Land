//! # LibraryStore::Build::Emit::Command_Registry

/// The command registry as generated Rust: `DIGEST`, `COUNT`, `ALL`, `Known`,
/// `ID::*`, with `ALL` and the `ID::*` constants decoded from one shared id
/// pool and side/row index columns.
pub fn Fn(Rows:&[crate::Contract::Command::Type]) -> Result<String, String> {
	let mut IDs:Vec<(String, String)> = Rows
		.iter()
		.filter(|Each| !Each.ID.is_empty())
		.map(|Each| (Each.ID.clone(), Each.Side.clone()))
		.collect();

	IDs.sort();

	IDs.dedup();

	let List = IDs
		.iter()
		.map(|(ID, Side)| format!("{ID}|{Side}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let Count = IDs.len();

	let mut Pool:Vec<String> = Vec::new();

	let mut Sides:Vec<String> = Vec::new();

	let mut ID_Index:Vec<u16> = Vec::new();

	let mut Side_Index:Vec<u8> = Vec::new();

	for (ID, Side) in &IDs {
		let Index = match Pool.iter().position(|Each| Each == ID) {
			Some(Index) => Index,

			None => {
				Pool.push(ID.clone());

				Pool.len() - 1
			},
		};

		ID_Index.push(Index as u16);

		let Side_At = match Sides.iter().position(|Each| Each == Side) {
			Some(Index) => Index,

			None => {
				Sides.push(Side.clone());

				Sides.len() - 1
			},
		};

		Side_Index.push(Side_At as u8);
	}

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	let mut Emitted = bbtree::unsync::BBTreeSet::new();

	let mut Consts:Vec<(String, u16)> = Vec::new();

	for (ID, _) in &IDs {
		let Name:String = ID
			.chars()
			.map(|Each| if Each.is_alphanumeric() { Each } else { '_' })
			.collect();

		let Name = if Name
			.chars()
			.next()
			.map(|Each| Each.is_ascii_digit())
			.unwrap_or(true)
		{
			format!("_{Name}")
		} else {
			Name
		};

		let Name = Acronym::Fn(&Name);

		if !Emitted.insert(ID.clone()) {
			continue;
		}

		let mut Unique = Name.clone();

		let mut Suffix = 2usize;

		while !Seen.insert(Unique.to_lowercase()) {
			Unique = format!("{Name}_{Suffix}");

			Suffix += 1;
		}

		let Index = Pool
			.iter()
			.position(|Each| Each == ID)
			.map(|Each| Each as u16)
			.unwrap_or(0);

		Consts.push((Unique, Index));
	}

	let Header = Header_Asset::Fn(Command_Header_Text::Const);

	let mut Out = String::new();

	Out.push_str(&Header);

	Out.push('\n');

	Out.push_str(&format!("pub const DIGEST:&str = {:?};\n\n", Digest));

	Out.push_str(&format!("pub const COUNT:usize = {Count}usize;\n\n"));

	Out.push_str(
		"/// Shared command id string pool.\nconst STRINGS:&[&'static str] = &[\n",
	);

	for Value in &Pool {
		Out.push_str(&format!("\t{:?},\n", Value));
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Shared command side string pool.\nconst SIDES:&[&'static str] = &[\n",
	);

	for Value in &Sides {
		Out.push_str(&format!("\t{:?},\n", Value));
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Row index into the command id pool.\nconst ID_INDEX:&[u16] = &[\n",
	);

	for Chunk in ID_Index.chunks(16) {
		let Line:Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		Out.push_str(&format!("\t{},\n", Line.join(", ")));
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Row index into the command side pool.\nconst SIDE_INDEX:&[u8] = &[\n",
	);

	for Chunk in Side_Index.chunks(16) {
		let Line:Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		Out.push_str(&format!("\t{},\n", Line.join(", ")));
	}

	Out.push_str("];\n\n");

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Out.push_str(&format!("const fn Build_All() -> [(&'static str, &'static str); {Count}] {{\n\tlet mut Rows:[(&'static str, &'static str); {Count}] = [(\"\", \"\"); {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = (Text(STRINGS, ID_INDEX, Index), SIDES[SIDE_INDEX[Index] as usize]);\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"));

	Out.push_str(
		"pub const ALL:&[(&'static str, &'static str)] = &Build_All();\n\n",
	);

	Out.push_str("/// Returns `true` when any row's first field equals `ID`.\npub fn Known(ID:&str) -> bool {\n\tALL.iter().any(|(Each, _)| *Each == ID)\n}\n\n");

	Out.push_str("/// Command ids as constants, named from the id with non-alphanumeric\n/// characters replaced by `_`; colliding names receive a numeric suffix\n/// so identifiers stay unique on case-insensitive filesystems.\n#[allow(non_upper_case_globals)]\npub mod ID {\n\tmacro_rules! ID_Constant {\n\t\t($($Name:ident => $Index:literal),* $(,)?) => {\n\t\t\t$(\n\t\t\t\tpub const $Name:&str = STRINGS[$Index];\n\t\t\t)*\n\t\t};\n\t}\n\n\tID_Constant! {\n");

	for (Name, Index) in &Consts {
		Out.push_str(&format!("\t\t{Name} => {Index},\n"));
	}

	Out.push_str("\t}\n\n\tuse super::STRINGS;\n}\n");

	Ok(Out)
}

/// The canonical acronym casing owner: mapping tables, boundary rule and
/// normalization shared by the command registry generator and Maintain's
/// naming validator.
pub mod Acronym;

use super::*;
