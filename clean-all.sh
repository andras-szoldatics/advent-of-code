#!/bin/bash

source "$(dirname -- "${BASH_SOURCE[0]}")/scripts/common.sh" || exit 1

function clean_day_cpp() {
    [[ -d "$1/build" ]] || return 0
    pushd "$1" &>/dev/null || exit 1

    echo
    echo "=== CLEANING DAY ==="
    echo "$(pwd)"

    echo
    run_step "rm ./build ..." rm -rf ./build || exit 1

    popd &>/dev/null
}


function clean_day_rust() {
    pushd "$1" &>/dev/null || exit 1

    echo
    echo "=== CLEANING DAY ==="
    echo "$(pwd)"

    echo
    run_step "cargo clean ..." cargo clean || exit 1

    popd &>/dev/null
}


run_for_each_year clean_day_cpp clean_day_rust || exit 1

echo
echo "=== DONE ==="
