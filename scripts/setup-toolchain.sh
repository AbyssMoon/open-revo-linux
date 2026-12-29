#!/bin/bash
# Install Rust via rustup and Qt 6.8.3 via aqtinstall in .toolchain/. Requires curl, Python 3, GCC, G++,
# make and system libGL.
#
# If download.qt.io is unavailable, specify a mirror.
#   QT_MIRROR=https://mirror.yandex.ru/mirrors/qt.io/ ./scripts/setup-toolchain.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TC="$ROOT/.toolchain"
QT_VERSION=6.8.3
mkdir -p "$TC"

export RUSTUP_HOME="$TC/rustup" CARGO_HOME="$TC/cargo"
if [ ! -x "$CARGO_HOME/bin/cargo" ]; then
    curl -sSf https://sh.rustup.rs -o "$TC/rustup-init.sh"
    sh "$TC/rustup-init.sh" -y --no-modify-path --profile minimal
fi

if [ ! -d "$TC/qt/$QT_VERSION/gcc_64" ]; then
    python3 -m venv "$TC/venv"
    "$TC/venv/bin/pip" install --quiet aqtinstall
    AQT_CFG=() AQT_BASE=()
    if [ -n "${QT_MIRROR:-}" ]; then
        # Fetch checksums from the mirror too so aqt does not hang on an unreachable download.qt.io.
        printf '[aqt]\nbaseurl: %s\n\n[mirrors]\ntrusted_mirrors:\n    %s\nfallbacks:\n    %s\n' \
            "$QT_MIRROR" "$QT_MIRROR" "$QT_MIRROR" > "$TC/aqt-settings.ini"
        AQT_CFG=(-c "$TC/aqt-settings.ini")
        AQT_BASE=(--base "$QT_MIRROR")
    fi
    "$TC/venv/bin/aqt" "${AQT_CFG[@]}" install-qt "${AQT_BASE[@]}" \
        linux desktop "$QT_VERSION" linux_gcc_64 -O "$TC/qt"
fi

# The linker needs libGL.so even when only libGL.so.1 is installed.
mkdir -p "$TC/linkfix"
GL="$(/sbin/ldconfig -p | awk '/libGL\.so\.1 .*x86-64/ {print $NF; exit}')"
[ -n "$GL" ] || { echo "libGL.so.1 not found (mesa-libGL or libgl1)" >&2; exit 1; }
ln -sf "$GL" "$TC/linkfix/libGL.so"

echo "Ready. Run source env.sh && cargo build --workspace"
