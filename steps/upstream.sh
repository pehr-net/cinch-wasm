# Sourced by the steps that read the specification's source: its repository, tag and commit,
# from upstream.json, and where the fetch step leaves it.
read -r UPSTREAM_REPO UPSTREAM_TAG UPSTREAM_COMMIT < <(python3 -I -c '
import json; u = json.load(open("upstream.json"))["upstreams"]["wasm-spec"]; print(u["repo"], u["tag"], u["commit"])')
UPSTREAM_SRC="$PORT_SRC/wasm-spec-$UPSTREAM_TAG"
