#!/bin/bash
# Create dist/openrevo-portable for use with ./run.sh without installation.
#
#   --no-archive skips the tar.xz step for package builds.
set -euo pipefail

ARCHIVE=1
[ "${1:-}" = --no-archive ] && ARCHIVE=0

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=../env.sh
source "$ROOT/env.sh"
python3 "$ROOT/scripts/check-translations.py"

OUT="$ROOT/dist/openrevo-portable"
if [ -n "$QT_DIR" ]; then
    QT_LIB="$QT_DIR/lib" QT_QML="$QT_DIR/qml" QT_PLUGINS="$QT_DIR/plugins"
    # Include all libraries shipped with bundled Qt, including ICU.
    LIB_RE='.'
else
    # With system Qt copy only Qt itself. This build works on the same distribution.
    QT_LIB="$($QMAKE -query QT_INSTALL_LIBS)"
    QT_QML="$($QMAKE -query QT_INSTALL_QML)"
    QT_PLUGINS="$($QMAKE -query QT_INSTALL_PLUGINS)"
    LIB_RE='^libQt6'
    echo "Warning: system Qt ($QT_LIB) limits this build to the current distribution" >&2
fi

cargo build --release --workspace --manifest-path "$ROOT/Cargo.toml"

rm -rf "$OUT"
mkdir -p "$OUT"/{bin,lib,plugins,qml,state}

cp "$ROOT"/target/release/{openrevod,openrevo,openrevo-gui} "$OUT/bin/"

# QML modules used by the GUI.
cp -a "$QT_QML/QtQuick" "$QT_QML/QtQml" "$OUT/qml/"
rm -rf "$OUT/qml/QtQuick/"{Particles,Dialogs,LocalStorage,Effects,VectorImage,Shapes,tooling}
# Fusion depends on Basic and impl.
rm -rf "$OUT/qml/QtQuick/Controls/"{Imagine,Material,Universal,FluentWinUI3,designer}
# Tray icon and menu from Qt.labs.platform.
mkdir -p "$OUT/qml/Qt/labs"
cp -a "$QT_QML/Qt/labs/platform" "$OUT/qml/Qt/labs/"

# X11, Wayland, image and input plugins.
for d in platforms wayland-decoration-client wayland-graphics-integration-client \
         wayland-shell-integration xcbglintegrations imageformats iconengines \
         platforminputcontexts; do
    [ -d "$QT_PLUGINS/$d" ] && cp -a "$QT_PLUGINS/$d" "$OUT/plugins/"
done
# Exclude unused platforms (eglfs, linuxfb and vnc).
rm -f "$OUT"/plugins/platforms/lib{qeglfs,qlinuxfb,qvnc,qminimalegl,qvkkhrdisplay}.so
mkdir -p "$OUT/plugins/platformthemes"
cp "$QT_PLUGINS"/platformthemes/libqxdgdesktopportal.so "$OUT/plugins/platformthemes/" 2>/dev/null || true

# Follow dependencies of binaries and plugins. Only copy libraries from the Qt directory.
mapfile -t objs < <(find "$OUT/bin/openrevo-gui" "$OUT/plugins" "$OUT/qml" -name '*.so*' -o -name openrevo-gui)
declare -A seen=()
queue=("${objs[@]}")
while [ ${#queue[@]} -gt 0 ]; do
    f="${queue[0]}"
    queue=("${queue[@]:1}")
    while read -r lib; do
        name="$(basename "$lib")"
        [ -n "${seen[$name]:-}" ] && continue
        [[ "$name" =~ $LIB_RE ]] || continue
        seen[$name]=1
        cp -L "$lib" "$OUT/lib/$name"
        queue+=("$QT_LIB/$name")
    done < <(LD_LIBRARY_PATH="$QT_LIB" ldd "$f" 2>/dev/null | awk -v q="$QT_LIB/" 'index($3, q) == 1 { print $3 }')
done

# Verify rendering before packaging. A mismatched qmlcachegen cache can crash before the first frame.
(
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    export XDG_CONFIG_HOME="$tmp" OPENREVO_SOCKET="$tmp/no-daemon.sock"
    export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software
    export QT_PLUGIN_PATH="$OUT/plugins" QML_IMPORT_PATH="$OUT/qml"
    export LD_LIBRARY_PATH="$OUT/lib"
    timeout 15 "$OUT/bin/openrevo-gui" --page 3 --screenshot "$tmp/system.png"
    test -s "$tmp/system.png" || { echo "Failed to render the Open Revo window" >&2; exit 1; }
)

# Bundle driver sources for ./build-driver.sh on the target kernel.
mkdir -p "$OUT/driver"
cp "$ROOT/packaging/common/build-module.sh" "$OUT/driver/"
cp -r "$ROOT"/third_party/tuxedo-drivers/src "$OUT/driver/"
cp "$ROOT"/third_party/tuxedo-drivers/{LICENSE,VERSION} "$OUT/driver/"

cp "$ROOT"/packaging/portable/{run.sh,build-driver.sh,README.txt} "$OUT/"
chmod +x "$OUT"/{run.sh,build-driver.sh}

echo
echo "Built $OUT ($(du -sh "$OUT" | cut -f1))"
echo "Highest required glibc version"
objdump -T "$OUT"/bin/* "$OUT"/lib/* 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1

[ "$ARCHIVE" = 1 ] || exit 0

# Release archive.
rm -f "$ROOT"/dist/openrevo-portable.tar.{gz,xz}
tar -C "$ROOT/dist" -cf - openrevo-portable | xz -9e -T0 > "$ROOT/dist/openrevo-portable.tar.xz"
echo "Archive: $ROOT/dist/openrevo-portable.tar.xz ($(du -h "$ROOT/dist/openrevo-portable.tar.xz" | cut -f1))"
