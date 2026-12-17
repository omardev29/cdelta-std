#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
shard=${1:?expected a shard index}
count=20
if [[ ! $shard =~ ^([0-9]|1[0-9])$ ]]; then
    echo 'Expected a shard index from 0 to 19' >&2
    exit 2
fi
export LC_ALL=C
revision=${GITHUB_SHA:-$(git rev-parse HEAD)}
export CDT_TEST_SEED=${CDT_TEST_SEED:-$((16#${revision:0:12} + shard))}

ordinal=0
for suite in lib contracts examples; do
    command=(cargo test --frozen --release)
    if [[ $suite == lib ]]; then
        command+=(--lib)
    else
        command+=(--test "$suite")
    fi
    listing=$("${command[@]}" --quiet -- --list)
    names=$(sed -n 's/: test$//p' <<<"$listing" | sort)
    selected=()
    while IFS= read -r name; do
        [[ -n $name ]] || continue
        if (( ordinal % count == shard )); then selected+=("$name"); fi
        (( ordinal += 1 ))
    done <<<"$names"
    if (( ${#selected[@]} )); then
        "${command[@]}" -- --exact --include-ignored --test-threads=2 "${selected[@]}"
    fi
done
