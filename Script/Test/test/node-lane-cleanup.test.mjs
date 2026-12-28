import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";

import { removeTreeWithRetry } from "../lib/node-lane.mjs";

/**
 * Run `body` with `fs.rmSync` temporarily replaced by `stub`.
 *
 * @param {(original: typeof fs.rmSync) => typeof fs.rmSync} stub
 * @param {() => void} body
 */
function withStubbedRemove(stub, body) {
	const original = fs.rmSync;
	fs.rmSync = stub(original);

	try {
		body();
	} finally {
		fs.rmSync = original;
	}
}

/**
 * @param {string} prefix
 * @returns {string}
 */
function makeTempTree(prefix) {
	const root = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
	fs.mkdirSync(path.join(root, "nested"), { recursive: true });
	fs.writeFileSync(path.join(root, "nested", "file.txt"), "locked");
	return root;
}

test("removeTreeWithRetry retries transient EPERM/EBUSY and removes the tree", () => {
	const root = makeTempTree("land-test-cleanup-retry-");
	let calls = 0;

	withStubbedRemove(
		(original) =>
			function (target, options) {
				calls++;

				if (calls <= 2) {
					const error = new Error("simulated sharing violation");
					// @ts-ignore test-only errno code
					error.code = calls === 1 ? "EPERM" : "EBUSY";
					throw error;
				}

				return original.call(fs, target, options);
			},
		() => {
			assert.equal(
				removeTreeWithRetry(root, { attempts: 5, delayMs: 2 }),
				true,
			);
			assert.equal(calls, 3);
			assert.equal(fs.existsSync(root), false);
		},
	);
});

test("removeTreeWithRetry never throws when the tree stays locked", () => {
	const root = makeTempTree("land-test-cleanup-stuck-");
	const originalWrite = process.stderr.write;
	let stderr = "";
	let calls = 0;
	process.stderr.write = /** @type {any} */ (
		(chunk) => {
			stderr += String(chunk);
			return true;
		}
	);

	try {
		withStubbedRemove(
			() =>
				function () {
					calls++;
					const error = new Error("simulated permanent lock");
					// @ts-ignore test-only errno code
					error.code = "EPERM";
					throw error;
				},
			() => {
				assert.equal(
					removeTreeWithRetry(root, { attempts: 3, delayMs: 2 }),
					false,
				);
				assert.equal(calls, 3);
				assert.match(stderr, /could not remove fixture root/);
			},
		);
	} finally {
		process.stderr.write = originalWrite;
		fs.rmSync(root, { force: true, recursive: true });
	}
});

test("removeTreeWithRetry returns true for a missing tree and ignores unrelated errors", () => {
	const missing = path.join(
		os.tmpdir(),
		`land-test-cleanup-missing-${process.pid}-${Date.now()}`,
	);
	assert.equal(
		removeTreeWithRetry(missing, { attempts: 1, delayMs: 1 }),
		true,
	);

	const root = makeTempTree("land-test-cleanup-other-");
	let calls = 0;

	withStubbedRemove(
		() =>
			function () {
				calls++;
				const error = new Error(
					"simulated ENOENT-style unrelated failure",
				);
				// @ts-ignore test-only errno code
				error.code = "EINVAL";
				throw error;
			},
		() => {
			assert.equal(
				removeTreeWithRetry(root, { attempts: 4, delayMs: 2 }),
				false,
			);
			assert.equal(calls, 1, "non-retryable codes are not retried");
		},
	);

	fs.rmSync(root, { force: true, recursive: true });
});
