#!/usr/bin/env bash
# Keep both invocations of Cargo and the comparison under one low-load lock.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${UNJW_LOW_LOAD_ROOT:-} != "$PWD" ]]; then
    exec tools/low-load bash benchmarks/measure-servlet-optimized.sh "$@"
fi
level=${1:-1}
if [[ $# -gt 2 || ! $level =~ ^[12]$ || ( $# == 2 && $2 != --threads && $2 != --matrix ) ]]; then
    echo "usage: $0 [1|2] [--threads|--matrix]" >&2
    exit 2
fi
trap 'cargo build --offline --locked --bin unjw' EXIT
cargo rustc --offline --locked --bin unjw -- -C opt-level="$level"
bash tests/compare-isolated-servlet.sh
if [[ ${2:-} == --matrix ]]; then
    python3 -B benchmarks/run_servlet_bench.py --dynamic --matrix \
        --result-name "servlet_matrix_cli_opt${level}.json"
    exit
fi
python3 -B benchmarks/run_servlet_bench.py --dynamic --owner-control \
    --result-name "servlet_dynamic_cli_opt${level}.json"

if [[ ${2:-} == --threads ]]; then
    python3 -B benchmarks/measure_servlet_threads.py --result-name "servlet_threads_cli_opt${level}.json"
fi
