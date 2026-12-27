#!/bin/sh
# Baut die Tests einmal und lässt sie gleichzeitig laufen. Aufruf: sh check.sh [Filter]
cargo test --release --no-run 2>&1 | grep -E "^error|^warning: unused|-->" -A6 | head -60
sh licenses.sh --check
cargo test --release -- --nocapture "$@" 2>/dev/null
