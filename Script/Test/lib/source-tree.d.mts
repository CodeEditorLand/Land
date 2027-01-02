export function Read(Root: string, Relative: string): string;

export function ReadTree(
	Root: string,
	Relative: string,
	Options?: { Extension?: string; Router?: boolean },
): string;
