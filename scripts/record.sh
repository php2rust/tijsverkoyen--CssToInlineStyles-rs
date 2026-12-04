#!/usr/bin/env bash
# Record test vectors from real PHP and tijsverkoyen/css-to-inline-styles
# (the oracle in oracle/, Docker) into the crate's tests/data/.
#
#   scripts/record.sh    crates/css-to-inline-styles/tests/data/convert.json
#                        (CssToInlineStyles::convert() on the recorder's
#                        edge cases)
#
# Run scripts/fetch-upstream.sh first: the recorder loads the package and
# symfony/css-selector from upstream/.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
export MSYS_NO_PATHCONV=1

if [[ ! -d upstream/tijsverkoyen/css-to-inline-styles || ! -d upstream/symfony/css-selector ]]; then
    echo "upstream/ is not fetched: run scripts/fetch-upstream.sh" >&2
    exit 1
fi

# Build the image first, with its log on stderr, so that the build log
# does not go into the recorder's JSON output.
docker compose -f oracle/compose.yaml build php >&2
out=crates/css-to-inline-styles/tests/data/convert.json
mkdir -p oracle/out
tmp=$(mktemp -p oracle/out)
docker compose -f oracle/compose.yaml run --rm -T php oracle/recorders/css_to_inline_styles.php > "$tmp"
python -c 'import json,sys; print(len(json.load(open(sys.argv[1], encoding="utf-8"))), "entries")' "$tmp"
mv "$tmp" "$out"
echo "written to $out"
