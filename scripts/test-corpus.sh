#!/bin/bash
# Runs the base (ANSI) corpus tests.
#
# Plain `tree-sitter test` mis-attributes some base tests to a dialect parser
# when the root tree-sitter.json lists several grammars (40 spurious failures
# on a correct tree), so scope the config to the base grammar first - the same
# trick .github/workflows/ci.yml uses for the base job - then restore it.
# The backup is a plain copy, not `git checkout`, so uncommitted edits to
# tree-sitter.json survive the round-trip.
set -e
cp tree-sitter.json /tmp/tree-sitter.json.bak
trap 'cp /tmp/tree-sitter.json.bak tree-sitter.json' EXIT
jq '.grammars |= map(select(.path == "."))' /tmp/tree-sitter.json.bak > tree-sitter.json
npx tree-sitter test "$@"
