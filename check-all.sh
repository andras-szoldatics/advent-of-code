#!/bin/bash

source "$(dirname -- "${BASH_SOURCE[0]}")/scripts/common.sh" || exit 1

function check_day_cpp() {
    pushd "$1" &>/dev/null || exit 1

    echo
    echo "=== CHECKING DAY ==="
    echo $(pwd)

    echo
    echo "--- building project ---"
    mkdir -p build
    pushd ./build &>/dev/null

    run_step "cmake ..." cmake -DCMAKE_BUILD_TYPE=Debug .. || exit 1
    run_step "build ..." cmake --build . || exit 1

    popd &>/dev/null
    popd &>/dev/null
}


function check_day_rust() {
    pushd "$1" &>/dev/null || exit 1

    echo
    echo "=== CHECKING DAY ==="
    echo $(pwd)

    echo
    run_step "cargo ..." cargo build || exit 1

    popd &>/dev/null
}


run_for_each_year check_day_cpp check_day_rust || exit 1

echo
echo "=== DONE ==="
