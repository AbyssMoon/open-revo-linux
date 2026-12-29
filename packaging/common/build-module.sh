#!/bin/sh
# Shared build entry point for DKMS, portable builds and scripts/build-driver.sh.
set -eu
kdir=$1
out=$2
shift 2
# Ubuntu Mainline may need gcc-15 on a gcc-13 system. Leave unversioned Fedora GCC and Clang alone.
cc=
if [ -r "$kdir/.config" ]; then
    cc=$(sed -nE 's/^CONFIG_CC_VERSION_TEXT="([a-zA-Z0-9_]+-linux-gnu-)?(gcc-[0-9]+)([ "].*)$/\2/p' "$kdir/.config")
fi
if [ -n "$cc" ]; then
    if ! command -v "$cc" >/dev/null 2>&1; then
        echo "openrevo: $kdir requires $cc. Install $cc and rebuild." >&2
        if command -v apt-get >/dev/null 2>&1; then
            echo "openrevo: if available, run sudo apt install $cc" >&2
        fi
        exit 1
    fi
    set -- "$@" "CC=$cc"
fi
exec make -C "$kdir" "M=$out" "$@" modules
