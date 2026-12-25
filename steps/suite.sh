# A test program built by Stage 3, the compiler users install, and run (port.json, step
# "stage3"). Arguments: the optimisation level (2), then the program (main.cinch).
set -eo pipefail
CINCH_SHARED_CACHE="$CINCH_STAGE3_CACHE" "$CINCH_PROJECT" --stage "$CINCH_STAGE3" --root . \
  --out "$PORT_CACHE/programs" --opt "${1:-2}" "${2:-main.cinch}" --run 2>&1 | tail -40
