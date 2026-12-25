# wasmparser judging the reader (README, "Conformance"): conformance.cinch built by Stage 3 and
# conformance/judge run over it; the result is left in PORT_OUT for the driver to bring back as
# conformance/wasmparser.json, with the lockfile it was built by (port.json, step "judge"). Argument: the optimisation level (2).
set -eo pipefail
lock=conformance/judge/Cargo.lock
[ -s $lock ] || cp "$PORT_SRC/judge.lock" $lock || { echo "no lockfile: run the fetch step first" >&2; exit 1; }
cp $lock "$PORT_OUT/judge.lock"
out="$PORT_CACHE/programs"
rm -f "$out/conformance"
CINCH_SHARED_CACHE="$CINCH_STAGE3_CACHE" "$CINCH_PROJECT" --stage "$CINCH_STAGE3" --root . \
  --out "$out" --opt "${1:-2}" conformance.cinch 2>&1 | tail -3
[ -x "$out/conformance" ] || { echo "conformance.cinch: build failed"; exit 1; }
cargo build --release --offline --locked --quiet --manifest-path conformance/judge/Cargo.toml \
  --target-dir "$PORT_CACHE/judge"
"$PORT_CACHE/judge/release/cinch-wasm-judge" "$out/conformance" "$PORT_OUT/wasmparser.json" "$(date +%F)"
