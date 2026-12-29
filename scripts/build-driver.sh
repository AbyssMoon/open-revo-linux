#!/bin/bash
# Build patched modules in build/driver without root. Requires kernel headers, GCC and make.
#
#   ./scripts/build-driver.sh [KERNEL_VERSION]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
KVER="${1:-$(uname -r)}"
KDIR="/lib/modules/$KVER/build"
# Containers may have kernel-devel without a matching running kernel.
[ -d "$KDIR" ] || KDIR="/usr/src/kernels/$KVER"
OUT="$ROOT/build/driver"

[ -d "$KDIR" ] || { echo "No headers for kernel $KVER ($KDIR)" >&2; exit 1; }
rm -rf "$OUT"
mkdir -p "$OUT"
cp -r "$ROOT"/third_party/tuxedo-drivers/src/. "$OUT/"
sh "$ROOT/packaging/common/build-module.sh" "$KDIR" "$OUT" -j"$(nproc)"
echo
echo "Build complete"
find "$OUT" -name '*.ko' -printf '  %P\n' | sort
