Land / Container / Hindsight — additive development-only candidate

Copy the Hindsight directory under Land/Container. Existing telemetry files are unchanged.
Requires Docker Compose v2, Docker's local-image-capable build driver, Git, Bash, Python 3.
From outer repository, initialize the pinned Dependency/HindSight checkout if authorized.
The parent gitlink is the default source pin; for a standalone Land checkout use explicit
HINDSIGHT_SOURCE and HINDSIGHT_REVISION. Build.sh uses committed source only.

cd Land/Container/Hindsight
cp Runtime.env.example Runtime.env
chmod 600 Runtime.env
# Edit locally: provider base URL, model, key, independently generated local API and UI keys.
cp Language/Example.json Language/Selected.json
./Build.sh
./Up.sh
# After /health is healthy:
python3 Provision.py plan
python3 Provision.py bootstrap --apply-config
python3 Provision.py pin maintain.knowledge.redb
# Provision.py dry-run /path/to/authorized/research.txt

Use 127.0.0.1:8888 for API; 127.0.0.1:9999 for Control Plane.
Set Hermes HINDSIGHT_API_KEY to the local API key, not the LLM provider key.
Do not start this service while an old instance owns those ports. Separate named volume by
default; never mount an existing database into two servers. Backup and verify migration first.
Down.sh does not delete the volume. Do not run compose down -v for routine upgrades.

Image.json records local image config IDs and the upstream source revision, not reproducible
OCI manifest digests. Up refuses a stale recorded image. The language is a read-only bind
mount read once per server start. Recreate the service to load a different selection, and
use /ext/language/manifest to verify the digest. The server extension only resolves terms
and refines a query from a selected artifact; it does not execute queries, evaluate skills,
perform migrations, or grant authority. It uses the same local operator key as the core API.
This is a single-operator development example, not tenant isolation. Do not expose it remotely.

The local bootstrap creates two Memory Banks and a distinct Knowledge Bank. --apply-config
is explicit and can replace existing strategy maps; inspect/merge current overrides before
using on existing banks. The intake pin is a chunks-mode, revision-addressed candidate,
not an admission. Document-exists checks are best effort for one importer, not a transactional
exactly-once protocol. The sample term references source history and needs review for current use.

Runtime.env is not a security boundary: Docker inspect exposes runtime env to Docker operators.
No credentials are included in image build context or language artifacts. Cloudflare inference
is remote; approve corpus transfer and logging/retention policy before using it. Select a local
compatible inference provider for sensitive material. The given model name is user-supplied,
not verified for compatibility or availability. Local ML models may require network access at
build/startup. Production needs versioned model/base digests, tested backup/restore and a broker.

Offline test: python3 Test.py. Docker image and live APIs must be tested on the local machine.
