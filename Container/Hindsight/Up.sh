#!/usr/bin/env bash
set -euo pipefail
Dir=$(cd -- "$(dirname -- "$0")" && pwd)
[[ -f "$Dir/Runtime.env" && -f "$Dir/Language/Selected.json" ]] || {
	echo 'Select a language and configure Runtime.env first.' >&2; exit 1
}
if grep -q 'REPLACE_' "$Dir/Runtime.env"; then
	echo 'Runtime.env contains placeholders.' >&2; exit 1
fi
# Refuse to use an image other than the one the explicit build recorded.
python3 - "$Dir/Image.json" <<'PY'
import json, subprocess, sys
expected = json.load(open(sys.argv[1]))['image_id']
actual = subprocess.check_output(['docker','image','inspect','--format','{{.Id}}','land/hindsight:local'],text=True).strip()
if actual != expected:
    raise SystemExit('Selected local image does not match the recorded build.')
PY
docker compose --env-file "$Dir/Runtime.env" -f "$Dir/Compose.yaml" up -d --no-build
