/**
 * # Script/Test/lib/source-tree.mjs: one recursive router and leaves source reader for JS and TS test targets.
 *
 * The reader walks a tree under a root, keeps files matching an optional extension
 * filter, sorts the paths and joins their UTF-8 text with a newline. `Router` also
 * includes `<Relative>.rs` when present.
 */

import fs from "node:fs";
import path from "node:path";

export const Read = (Root, Relative) =>
	fs.readFileSync(path.join(Root, Relative), "utf8");

export const ReadTree = (Root, Relative, Options = {}) => {
	const { Extension = ".rs", Router = true } = Options;

	const Files = [];

	if (Router) {
		const File = path.join(Root, `${Relative}.rs`);

		if (fs.existsSync(File)) {
			Files.push(File);
		}
	}

	const Base = path.join(Root, Relative);

	if (fs.existsSync(Base) && fs.statSync(Base).isDirectory()) {
		const Walk = (Directory) => {
			for (const Entry of fs.readdirSync(Directory, {
				withFileTypes: true,
			})) {
				const At = path.join(Directory, Entry.name);

				if (Entry.isDirectory()) {
					Walk(At);
				} else if (
					Entry.isFile() &&
					(Extension === "" || Entry.name.endsWith(Extension))
				) {
					Files.push(At);
				}
			}
		};

		Walk(Base);
	}

	Files.sort();

	return Files.map((At) => fs.readFileSync(At, "utf8")).join("\n");
};

