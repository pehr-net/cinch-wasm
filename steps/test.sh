# The test suite, or the program named first, built by the seed compiler; further arguments
# go to `cinch run` (port.json, step "test").
set -e
entry=main.cinch
case "${1:-}" in *.cinch) entry=$1; shift ;; esac
exec "$CINCH" run "$entry" "$@" 2>&1
