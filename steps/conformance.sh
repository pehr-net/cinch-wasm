# The specification's own test suite judging the reader (README, "Conformance"): conformance.cinch
# built by Stage 3, and conformance/suite.py putting the suite's modules to it; the result is left
# in PORT_OUT for the driver to bring back as conformance/result.json (port.json, step
# "conformance"). Argument: the optimisation level (2).
set -eo pipefail
. steps/upstream.sh
[ -e "$UPSTREAM_SRC/.fetched" ] || { echo "no upstream source: run the fetch step first" >&2; exit 1; }
out="$PORT_CACHE/programs"
rm -f "$out/conformance"
CINCH_SHARED_CACHE="$CINCH_STAGE3_CACHE" "$CINCH_PROJECT" --stage "$CINCH_STAGE3" --root . \
  --out "$out" --opt "${1:-2}" conformance.cinch 2>&1 | tail -15
[ -x "$out/conformance" ] || { echo "conformance.cinch: build failed"; exit 1; }
python3 -I conformance/suite.py "$out/conformance" "$UPSTREAM_SRC/test/core" "$PORT_OUT/result.json"
