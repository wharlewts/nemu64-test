#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
here=$PWD/tools/host-checks
if [[ ${1:-} == --baseline ]]; then
    mkdir "$tmp/base"
    git archive 2084333b19399632d9f33a734b3c053392d60b65 src/rsp src/tests/rsp | tar -x -C "$tmp/base"
    (
        cd "$tmp/base"
        python3 -E "$here/check_rsp.py" original
        python3 -E "$here/rsp_fixture.py" > "$tmp/base.rs"
        cat "$here/rsp_host.rs" >> "$tmp/base.rs"
        rustc --edition 2021 -O "$tmp/base.rs" -o "$tmp/original"
        "$tmp/original" original
    )
fi
python3 -E "$here/check_rsp.py" patched
python3 -E "$here/rsp_fixture.py" > "$tmp/rsp.rs"
cat "$here/rsp_host.rs" >> "$tmp/rsp.rs"
rustc --edition 2021 -O "$tmp/rsp.rs" -o "$tmp/rsp"
"$tmp/rsp" patched
cat "$here/rows_host.rs" > "$tmp/rows.rs"
sed -n '/^fn check_distinct_rows(/,/^}/p' src/tests/sp_memory/dma.rs >> "$tmp/rows.rs"
rustc --edition 2021 -O "$tmp/rows.rs" -o "$tmp/rows"
"$tmp/rows"
