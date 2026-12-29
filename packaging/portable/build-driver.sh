#!/bin/bash
# Build for the running kernel under driver/build without root. Requires kernel headers, GCC and make.
set -euo pipefail
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
KDIR="/lib/modules/$(uname -r)/build"
OUT="$HERE/driver/build"

[ -d "$KDIR" ] || { echo "Missing kernel headers. Install kernel-devel or linux-headers-$(uname -r)" >&2; exit 1; }
rm -rf "$OUT"
cp -r "$HERE/driver/src" "$OUT"
sh "$HERE/driver/build-module.sh" "$KDIR" "$OUT" -j"$(nproc)"
echo
echo "Built modules for kernel $(uname -r) in $OUT"
