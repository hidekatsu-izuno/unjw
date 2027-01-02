#!/usr/bin/env bash
# Run via tools/low-load bash tests/check-host-dependencies.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

dependencies() {
    # Wasmtime uses wit-component in a build-time procedural macro.
    cargo tree --locked --offline --no-default-features -p "$@" --edges normal,no-proc-macro --prefix none --format '{p}' |
        awk '{print $1}' | LC_ALL=C sort -u
}
exclude() {
    local package=$1 tree=$2
    shift 2
    for unwanted in "$@"; do
        if grep -Fxq "$unwanted" <<<"$tree"; then
            echo "$package unexpectedly depends on $unwanted" >&2
            exit 1
        fi
    done
}
for feature in net http crypto i18n; do
    package=unjw-$feature
    tree=$(dependencies "$package")
    exclude "$package" "$tree" unjw-host-runtime unjw-core wasmtime
    case $feature in
        net) exclude "$package" "$tree" unjw-http hyper unjw-tls ;;
        http) exclude "$package" "$tree" unjw-net unjw-tls ;;
        crypto) exclude "$package" "$tree" unjw-tls unjw-xml ;;
    esac
done
# Optional specifications must be usable independently of each other.
for feature in servlet rest json tools classfile tls time regex; do
    package=unjw-$feature
    tree=$(dependencies "$package")
    exclude "$package" "$tree" unjw-host-runtime wit-component wasm-compose
    for peer in servlet rest json tools classfile; do
        if [[ $feature != "$peer" ]]; then
            exclude "$package" "$tree" "unjw-$peer"
        fi
    done
done
native=$(dependencies unjw --features native-runtime)
exclude native "$native" wasmtime-internal-cranelift cranelift-codegen wasm-compose wit-component wat
compiler=$(dependencies unjw --features compiler)
for dep in wasm-compose wit-component wat wasmtime-internal-cranelift; do
    grep -Fxq "$dep" <<<"$compiler" || { echo "missing compiler dependency $dep" >&2; exit 1; }
done
echo "PASS host dependency boundaries"
