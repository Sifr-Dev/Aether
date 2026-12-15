#!/usr/bin/env bash
# Measured benchmark for Aether: times the existing test suite.
# This measures test-suite wall time on the current machine; it is not a
# cryptographic micro-benchmark.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "Hardware: $(uname -a)"
echo "Threads: $(nproc)"
if command -v lscpu >/dev/null 2>&1; then
  lscpu | grep -E 'Model name' || true
fi
echo "Command: /usr/bin/time -v cargo test --workspace --locked -- --test-threads=1"

if [ -x /usr/bin/time ]; then
  /usr/bin/time -v cargo test --workspace --locked -- --test-threads=1
else
  # Fallback: use bash time and record wall-clock elapsed seconds.
  start=$(date +%s)
  cargo test --workspace --locked -- --test-threads=1
  end=$(date +%s)
  echo "Elapsed: $((end - start))s"
fi
