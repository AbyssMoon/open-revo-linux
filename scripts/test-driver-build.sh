#!/bin/bash
# Run without root. Mock make, DKMS and systemd only inside the test directory.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export TRACE="$tmp/trace"
export PATH="$tmp:$PATH"
mkdir -p "$tmp/modules/test/build"
cat > "$tmp/make" <<'SH'
#!/bin/sh
echo "$@" > "$TRACE"
SH
chmod +x "$tmp/make"
build() { sh packaging/common/build-module.sh "$tmp" "$tmp/out" -j2; }
echo 'CONFIG_CC_VERSION_TEXT="x86_64-linux-gnu-gcc-999 (Ubuntu)"' > "$tmp/.config"
if build 2>"$tmp/error"; then exit 1; fi
grep -q gcc-999 "$tmp/error"
test ! -e "$TRACE"
ln -s make "$tmp/gcc-15"
echo 'CONFIG_CC_VERSION_TEXT="x86_64-linux-gnu-gcc-15 (Ubuntu)"' > "$tmp/.config"
build
grep -q 'CC=gcc-15 ' "$TRACE"
echo 'CONFIG_CC_VERSION_TEXT="gcc (GCC) 16.2.1"' > "$tmp/.config"
build
if grep -q 'CC=' "$TRACE"; then exit 1; fi

sed "s|/lib/modules/|$tmp/modules/|g;s|/var/lib/dkms/|$tmp/dkms/|g" packaging/common/dkms-setup.sh > "$tmp/setup"
cat > "$tmp/dkms" <<'SH'
#!/bin/sh
echo "${0##*/} $*" >> "$TRACE"
case "$1" in
    status) echo 'openrevo-drivers/old, test, x86_64: installed' ;;
    build) exit "${FAIL:-0}" ;;
esac
SH
chmod +x "$tmp/dkms"
for cmd in modprobe systemctl; do ln -s dkms "$tmp/$cmd"; done
printf '#!/bin/sh\necho test\n' > "$tmp/uname"
chmod +x "$tmp/uname"
if FAIL=1 sh "$tmp/setup" install new; then exit 1; fi
if grep -Eq '^(modprobe|systemctl|dkms (install|remove))' "$TRACE"; then exit 1; fi
sh "$tmp/setup" install new
grep -q '^dkms install .* -k test' "$TRACE"
grep -q '^dkms remove .* -v old' "$TRACE"
