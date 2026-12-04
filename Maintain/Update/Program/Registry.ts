/**
 * Maintain/Update/Program/Registry.ts - which dependencies Land governs.
 *
 * Two classes of dependency exist in this tree, and they update in opposite
 * directions:
 *
 *   CHAIN   - patched from Dependency/ or vendored. The public registry does
 *             not decide these; Land does. Their only legal version is
 *             `effectiveLatest[name]`, and when that entry is absent the
 *             manifest's own value stands. The availability layer (cargo
 *             upgrade, ncu) never sees them.
 *
 *   PUBLIC  - everything else. Land has no opinion; the availability layer
 *             proposes the newest release and the policy's allow/reject
 *             decides whether it lands.
 *
 * The ledger lives in Policy.json under "registry", so bumping the Tauri
 * family is one edit to one file - not a hunt through patch tables.
 */

import type { Policy, RegistryPolicy } from "./Policy.ts";

export type Registry = RegistryPolicy;

/** The policy is the registry; there is no second file to drift from it. */
export const FromPolicy = (Policy: Policy): Registry => Policy.registry;

/** A chain dependency is governed by the registry, not by the registry's latest. */
export const IsChain = (Registry: Registry, Name: string): boolean =>
	Registry.chain.includes(Name);

/** The version Land has decided for a chain dependency, if it decided one. */
export const Governed = (
	Registry: Registry,
	Name: string,
): string | undefined => Registry.effectiveLatest[Name];

/**
 * Split a candidate list into the ones the availability layer may propose and
 * the ones the registry owns. Callers use this to keep the two paths apart.
 */
export const Partition = (
	Registry: Registry,
	Names: string[],
): { chain: string[]; public: string[] } => ({
	chain: Names.filter((Name) => IsChain(Registry, Name)),
	public: Names.filter((Name) => !IsChain(Registry, Name)),
});
