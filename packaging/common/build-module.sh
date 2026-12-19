#!/bin/sh
# Единая точка сборки для DKMS, portable и scripts/build-driver.sh.
set -eu
kdir=$1
out=$2
shift 2
# Ubuntu Mainline может требовать gcc-15 при системном gcc-13.
# Не подменяем компилятор Fedora (gcc без суффикса) и Clang.
cc=
if [ -r "$kdir/.config" ]; then
    cc=$(sed -nE 's/^CONFIG_CC_VERSION_TEXT="([a-zA-Z0-9_]+-linux-gnu-)?(gcc-[0-9]+)([ "].*)$/\2/p' "$kdir/.config")
fi
if [ -n "$cc" ]; then
    if ! command -v "$cc" >/dev/null 2>&1; then
        echo "openrevo: для $kdir нужен $cc. Установите $cc и повторите сборку." >&2
        if command -v apt-get >/dev/null 2>&1; then
            echo "openrevo: если пакет доступен, выполните sudo apt install $cc" >&2
        fi
        exit 1
    fi
    set -- "$@" "CC=$cc"
fi
exec make -C "$kdir" "M=$out" "$@" modules
