export const SavedEnvironment: Map<string, string | undefined>;

export function SetEnvironment(
	Key: string,
	Value: string | undefined,
): void;

export function RestoreEnvironment(): void;

export default SetEnvironment;
