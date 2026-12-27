/**
 * # Script/Validate/test/validators.test: every validator passes on this tree
 *
 * Each validator is read-only. Hard errors fail this test; warnings (tracked
 * debt) do not. Run: `node --test Script/Validate/test`
 *
 * If a generated artifact changed intentionally, update the golden first:
 * `node Script/Validate/CheckGolden.mjs --Update`.
 */
import assert from "node:assert/strict";
import test from "node:test";
import * as BundleDce from "../CheckBundleDce.mjs";
import * as Defines from "../CheckDefines.mjs";
import * as DtoContracts from "../CheckDtoContracts.mjs";
import * as FactDerivedKeys from "../CheckFactDerivedKeys.mjs";
import * as Golden from "../CheckGolden.mjs";
import * as KnowledgeDceParity from "../CheckKnowledgeDceParity.mjs";
import * as Profiles from "../CheckProfiles.mjs";
import * as RuntimeTs from "../CheckRuntimeTs.mjs";
import * as SharedFramework from "../CheckSharedFramework.mjs";
import * as TauriConfig from "../CheckTauriConfig.mjs";
import { Summarize } from "../lib/Harness.mjs";

const Validators = [
	Profiles,
	Golden,
	Defines,
	TauriConfig,
	DtoContracts,
	RuntimeTs,
	FactDerivedKeys,
	KnowledgeDceParity,
	SharedFramework,
	BundleDce,
];

for (const Validator of Validators) {
	test(`${Validator.Name}: no hard errors on the current tree`, () => {
		const Report = Validator.Run({});
		const Errors = Report.Results.filter((Each) => Each.Level === "error");

		assert.equal(
			Errors.length,
			0,
			Errors.map((Each) => `${Each.Check}: ${Each.Detail}`).join("\n"),
		);
		// A validator that skips (e.g. bundle-dce with no build output) still
		// emits an info result, so every validator must produce at least one.
		assert.ok(Report.Results.length > 0, "validator must report something");
		assert.equal(
			Summarize(Report).error,
			0,
			"summarized error count must agree with the results",
		);
	});
}
