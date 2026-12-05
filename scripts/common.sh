#!/bin/bash

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)" || return 1
RUST_YEAR=2025

function process_year() {
    local day

    for day in "$1"/day-*; do
        [ -d "$day" ] || continue

        if (( ${1##*/} >= RUST_YEAR )); then
            "$3" "$day" || {
                echo "=== FAILURE ==="
                return 1
            }
        else
            "$2" "$day" || {
                echo "=== FAILURE ==="
                return 1
            }
        fi
    done
}

function run_for_each_year() {
    local year

    for year in "$ROOT"/20[0-9][0-9]; do
        [ -d "$year" ] || continue
        process_year "$year" "$1" "$2" || return 1
    done
}

function run_step() {
    local label="$1"
    shift

    echo -n "$label "
    if "$@" &>/dev/null; then
        echo "[done]"
        return 0
    fi

    echo "[fail]"
    "$@"
    return 1
}
