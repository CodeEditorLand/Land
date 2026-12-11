#!/usr/bin/env bash
set -euo pipefail
Dir=$(cd -- "$(dirname -- "$0")" && pwd)
Parent=$(cd "$Dir/../../.." && pwd)
Source=${HINDSIGHT_SOURCE:-}
# HindSight is pinned under Land/Dependency/Development/Dependency; the outer
# Dependency/HindSight mount is the pre-move fallback and is used until the
# nested gitlink is committed.
Nested=$Parent/Land/Dependency/Development/Dependency
if [ -z "$Source" ]; then
	if [ -e "$Nested/HindSight/.git" ]; then Source=$Nested/HindSight; else Source=$Parent/Dependency/HindSight; fi
fi
Pin=${HINDSIGHT_REVISION:-}
if [ -z "$Pin" ]; then
	Pin=$(git -C "$Nested" ls-tree HEAD -- HindSight 2>/dev/null | awk '$1 == "160000" {print $3}' || true)
fi
if [ -z "$Pin" ]; then
	Pin=$(git -C "$Parent" ls-tree HEAD -- Dependency/HindSight 2>/dev/null | awk '$1 == "160000" {print $3}' || true)
fi
[[ "$Pin" =~ ^[0-9a-f]{40}$ ]] || {
	echo 'Expected a full HINDSIGHT_REVISION or parent gitlink' >&2; exit 1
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
