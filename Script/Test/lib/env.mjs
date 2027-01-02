/**
 * # Script/Test/lib/env.mjs: one shared test environment save/restore owner.
 *
 * `SetEnvironment` records one original `process.env` value once, then sets or
 * deletes the key. `RestoreEnvironment` restores every recorded value and
 * clears the saved map. `SavedEnvironment` is the one shared saved map.
 */

const SavedEnvironment = new Map();

const SetEnvironment = (Key, Value) => {
	if (!SavedEnvironment.has(Key)) SavedEnvironment.set(Key, process.env[Key]);

	if (Value === undefined) delete process.env[Key];
	else process.env[Key] = Value;
};

const RestoreEnvironment = () => {
	for (const [Key, Value] of SavedEnvironment) {
		if (Value === undefined) delete process.env[Key];
		else process.env[Key] = Value;
	}

	SavedEnvironment.clear();
};

export { RestoreEnvironment, SavedEnvironment, SetEnvironment };

export default SetEnvironment;
