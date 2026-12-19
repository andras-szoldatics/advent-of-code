#!/bin/bash
set -euo pipefail

if (( $# > 1 )); then
    echo "Usage: $0 [YEAR]" >&2
    exit 2
fi

source "$(dirname -- "${BASH_SOURCE[0]}")/scripts/common.sh" || exit 1

function check_day_cpp() {
    pushd "$1" &>/dev/null || exit 1

    if ! command -v clang-tidy >/dev/null 2>&1; then
        echo "clang-tidy is required to check C++ projects" >&2
        exit 127
    fi

    echo
    echo "=== CHECKING DAY ==="
    echo "$(pwd)"

    echo
    echo "--- building project ---"
    mkdir -p build
    pushd ./build &>/dev/null || exit 1

    run_step "cmake ..." cmake --fresh \
        -DCMAKE_BUILD_TYPE=Debug \
        -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
        "-DCMAKE_CXX_FLAGS=-Wall -Wextra -Werror" .. || exit 1
    run_step "build ..." cmake --build . || exit 1
    run_step "clang-tidy ..." clang-tidy -p . \
        --checks='-*,misc-include-cleaner' \
        --warnings-as-errors='*' ../main.cpp || exit 1

    popd &>/dev/null
    popd &>/dev/null
}


function check_day_rust() {
    pushd "$1" &>/dev/null || exit 1

    echo
    echo "=== CHECKING DAY ==="
    echo "$(pwd)"

    echo
    run_step "cargo ..." cargo build || exit 1
    run_step "cargo clippy ..." cargo clippy -- -D warnings || exit 1

    popd &>/dev/null
}


run_for_each_year check_day_cpp check_day_rust "${1:-}" || exit 1

echo
echo "=== DONE ==="
