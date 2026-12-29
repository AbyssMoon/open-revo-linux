#!/bin/bash
# Run Open Revo directly from this directory.
#
#   ./run.sh launches the daemon via sudo and starts the GUI. Use --mock for unprivileged emulation or
#   probe for a read-only driver check via sudo.
#
# On exit, stop the daemon and unload modules loaded by this script.
set -uo pipefail

HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
SOCK=/run/openrevo-test.sock
LOG="$HERE/state/daemon.log"
mkdir -p "$HERE/state"

export LD_LIBRARY_PATH="$HERE/lib"
export QT_PLUGIN_PATH="$HERE/plugins"
export QML_IMPORT_PATH="$HERE/qml"
export QML2_IMPORT_PATH="$HERE/qml"

# Load order. Unload in reverse.
MODULES=(tuxedo_compatibility_check tuxedo_keyboard uniwill_wmi tuxedo_io)
LOADED_MODULES=""
DPID=""

cleanup() {
    trap - EXIT HUP INT TERM
    if [ -n "$DPID" ]; then
        # Signal the daemon directly because sudo does not forward the signal.
        sudo pkill -TERM -f -- "bin/openrevod.* --socket $SOCK" 2>/dev/null
        wait "$DPID" 2>/dev/null
        sudo rm -f "$SOCK"
    fi
    if [ "$LOADED_MODULES" = 1 ]; then
        for ((i = ${#MODULES[@]} - 1; i >= 0; i--)); do
            sudo rmmod "${MODULES[$i]}" 2>/dev/null
        done
        echo "Driver modules unloaded."
    fi
}

ensure_driver() {
    [ -e /dev/tuxedo_io ] && return 0
    # Prefer installed driver modules.
    if modinfo tuxedo_io >/dev/null 2>&1; then
        sudo modprobe -a tuxedo_keyboard uniwill_wmi tuxedo_io && sleep 1 && return 0
    fi
    # Local modules built with ./build-driver.sh.
    local b="$HERE/driver/build"
    if [ -f "$b/tuxedo_io/tuxedo_io.ko" ]; then
        sudo modprobe -a led_class_multicolor sparse_keymap 2>/dev/null
        sudo insmod "$b/tuxedo_compatibility_check/tuxedo_compatibility_check.ko" &&
            sudo insmod "$b/tuxedo_keyboard.ko" &&
            sudo insmod "$b/uniwill_wmi.ko" &&
            sudo insmod "$b/tuxedo_io/tuxedo_io.ko" &&
            LOADED_MODULES=1 && sleep 1 && return 0
    fi
    echo "/dev/tuxedo_io is missing. Driver not found." >&2
    echo "Build it here with ./build-driver.sh (see README.txt)" >&2
    echo "or try the simulated interface with ./run.sh --mock" >&2
    return 1
}

start_daemon() {
    # Run the supplied daemon command in the background.
    "$@" --socket "$SOCK" --state "$HERE/state/state.json" </dev/null >"$LOG" 2>&1 &
    DPID=$!
    for _ in $(seq 50); do
        [ -S "$SOCK" ] && return 0
        if [ ! -d "/proc/$DPID" ]; then
            echo "Daemon exited with an error" >&2
            cat "$LOG" >&2
            DPID=""
            return 1
        fi
        sleep 0.1
    done
    echo "Daemon did not open its socket within 5 seconds. See $LOG" >&2
    return 1
}

MODE="${1:-}"
[ $# -gt 0 ] && shift

case "$MODE" in
    --mock)
        SOCK="${XDG_RUNTIME_DIR:-/tmp}/openrevo-mock.sock"
        trap cleanup EXIT HUP INT TERM
        # Mock mode runs directly without sudo.
        sudo() { "$@"; }
        start_daemon "$HERE/bin/openrevod" --mock || exit 1
        ;;
    probe)
        sudo -v || exit 1
        trap cleanup EXIT HUP INT TERM
        ensure_driver || exit 1
        sudo "$HERE/bin/openrevo" probe
        exit
        ;;
    "")
        echo "The daemon requires root privileges."
        sudo -v || exit 1
        trap cleanup EXIT HUP INT TERM
        ensure_driver || exit 1
        start_daemon sudo "$HERE/bin/openrevod" || exit 1
        echo "Daemon started. Log: $LOG"
        ;;
    *)
        sed -n '2,9p' "$0"
        exit 2
        ;;
esac

# Forward remaining arguments to the GUI (for example --page N).
OPENREVO_SOCKET="$SOCK" "$HERE/bin/openrevo-gui" "$@"
