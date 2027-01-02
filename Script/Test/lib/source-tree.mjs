/**
 * # Script/Test/lib/source-tree.mjs: one recursive router and leaves source reader for JS and TS test targets.
 *
 * `Walk` recursively collects files under a directory with optional extension and
 * directory-name exclusion filters. `Leaves` combines the optional `<Relative>.rs`
 * router with `Walk`, `ReadTree` joins the leaf texts with a newline, and `Read`
 * reads one relative file. Paths are sorted so concatenation is deterministic.
 */

import fs from "node:fs";
import path from "node:path";

export const Read = (Root, Relative) =>
	fs.readFileSync(path.join(Root, Relative), "utf8");

export const Walk = (Directory, Options = {}) => {
	const { Extensions = [".rs"], Exclude = [] } = Options;

	if (!fs.existsSync(Directory) || !fs.statSync(Directory).isDirectory()) {
		return [];
	}

	const Files = [];

	const Visit = (At) => {
		for (const Entry of fs.readdirSync(At, { withFileTypes: true })) {
			if (Entry.isDirectory()) {
				if (!Exclude.includes(Entry.name)) {
					Visit(path.join(At, Entry.name));
				}
			} else if (
				Entry.isFile() &&
				Extensions.some(
					(Extension) =>
						Extension === "" || Entry.name.endsWith(Extension),
				)
			) {
				Files.push(path.join(At, Entry.name));
			}
		}
	};

	Visit(Directory);

	Files.sort();

	return Files;
};

export const Leaves = (Root, Relative, Options = {}) => {
	const {
		Extension = ".rs",
		Extensions,
		Exclude = [],
		Router = true,
	} = Options;

	const Files = [];

	if (Router) {
		const File = path.join(Root, `${Relative}.rs`);

		if (fs.existsSync(File)) {
			Files.push(File);
		}
	}

	Files.push(
		...Walk(path.join(Root, Relative), {
			Extensions: Extensions ?? [Extension],
			Exclude,
		}),
	);

	Files.sort();

	return Files;
};

export const ReadTree = (Root, Relative, Options = {}) =>
	Leaves(Root, Relative, Options)
		.map((At) => fs.readFileSync(At, "utf8"))
		.join("\n");
