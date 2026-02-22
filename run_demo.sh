#!/usr/bin/env bash
set -euo pipefail

# Ensure examples exist
mkdir -p examples
echo "int main() { return 0; }" > examples/fact.oat
echo "int main() { return true; }" > examples/broken.oat

# Build once outside VHS for speed
#cargo build -p driver --release

# Run VHS
vhs demo/vhs/demo.tape
