#!/usr/bin/env bash
set -euo pipefail
Dir=$(cd -- "$(dirname -- "$0")" && pwd)
# Everything resolves inside this repository. The script never names the
# repository that contains it and never reaches above its own root.
Root=$(git -C "$Dir" rev-parse --show-toplevel 2>/dev/null || true)
[ -n "$Root" ] || Root=$(cd -- "$Dir/../.." && pwd)
Nested=$Root/Dependency/Development/Dependency
Source=${HINDSIGHT_SOURCE:-$Nested/HindSight}
Pin=${HINDSIGHT_REVISION:-$(git -C "$Nested" ls-tree HEAD -- HindSight 2>/dev/null | awk '$1 == "160000" {print $3}' || true)}
[[ "$Pin" =~ ^[0-9a-f]{40}$ ]] || {
	echo 'Expected a full HINDSIGHT_REVISION or a committed HindSight gitlink in Dependency/Development/Dependency' >&2; exit 1
}
[[ "$(git -C "$Source" rev-parse HEAD)" == "$Pin" ]] || {
	echo 'HindSight checkout differs from selected pin' >&2; exit 1
}
# Use committed bytes only; pipefail detects a failed archive as well as a failed build.
Base="land/hindsight-base:$Pin"
git -C "$Source" archive --format=tar "$Pin" | docker build --file docker/standalone/Dockerfile --target standalone --build-arg INCLUDE_LOCAL_MODELS=true --build-arg "PRELOAD_ML_MODELS=${PRELOAD_ML_MODELS:-true}" --label "org.opencontainers.image.revision=$Pin" --tag "$Base" -
BaseId=$(docker image inspect --format '{{.Id}}' "$Base")
docker build --pull=false --build-arg "HINDSIGHT_BASE=$Base" --label "org.opencontainers.image.revision=$Pin" --label "land.hindsight.base-image-id=$BaseId" --tag land/hindsight:local "$Dir"
ImageId=$(docker image inspect --format '{{.Id}}' land/hindsight:local)
# Local image IDs identify image configs, not registry manifest digests.
Temp=$(mktemp "$Dir/Image.json.XXXXXX")
trap 'rm -f "$Temp"' EXIT
printf '{"source_revision":"%s","base_image_id":"%s","image_id":"%s"}\n' "$Pin" "$BaseId" "$ImageId" >"$Temp"
mv "$Temp" "$Dir/Image.json"
