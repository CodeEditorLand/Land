export function Read(Root: string, Relative: string): string;

export function Walk(
	Directory: string,
	Options?: { Extensions?: string[]; Exclude?: string[] },
): string[];

export function Leaves(
	Root: string,
	Relative: string,
	Options?: {
		Extension?: string;
		Extensions?: string[];
		Exclude?: string[];
		Router?: boolean;
	},
): string[];

export function ReadTree(
	Root: string,
	Relative: string,
	Options?: {
		Extension?: string;
		Extensions?: string[];
		Exclude?: string[];
		Router?: boolean;
	},
): string;
