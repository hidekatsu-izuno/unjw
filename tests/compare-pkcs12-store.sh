#!/usr/bin/env bash
# Exchange real PKCS#12 files in both directions. Salts make binary comparisons invalid.
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 tests/native-pkcs12.py
