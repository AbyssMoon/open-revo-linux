#!/bin/bash
# Run sudo ./scripts/dev-daemon.sh with the driver loaded. Uses target/debug/openrevod,
# /run/openrevo-dev.sock, build/dev-state and build/daemon.log. Stop with Ctrl+C. Clients can run without
# root.
#   OPENREVO_SOCKET=/run/openrevo-dev.sock ./target/debug/openrevo status
#   OPENREVO_SOCKET=/run/openrevo-dev.sock ./target/debug/openrevo-gui
# Restart after rebuilding with touch build/dev-restart.
set -uo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
SOCK=/run/openrevo-dev.sock
[ "$(id -u)" = 0 ] || { echo "Root privileges required. Run sudo $0" >&2; exit 1; }
[ -e /dev/tuxedo_io ] || { echo "/dev/tuxedo_io is missing. Load the driver with modprobe tuxedo_io" >&2; exit 1; }

pkill -f "openrevod --socket $SOCK" && sleep 0.5
mkdir -p "$ROOT/build/dev-state"
PID=""
cleanup() {
    [ -n "$PID" ] && kill "$PID" 2>/dev/null && wait "$PID" 2>/dev/null
    rm -f "$SOCK"
    chown -R "${SUDO_UID:-0}:${SUDO_GID:-0}" "$ROOT/build/dev-state" "$ROOT/build/daemon.log" 2>/dev/null
}
trap cleanup EXIT

while true; do
    # Avoid a pipeline so $! is the daemon PID.
    "$ROOT/target/debug/openrevod" --socket "$SOCK" \
        --state "$ROOT/build/dev-state/state.json" >>"$ROOT/build/daemon.log" 2>&1 &
    PID=$!
    echo "Daemon started. Log: $ROOT/build/daemon.log"
    while kill -0 "$PID" 2>/dev/null && [ ! -e "$ROOT/build/dev-restart" ]; do sleep 0.5; done
    kill "$PID" 2>/dev/null
    wait "$PID" 2>/dev/null
    PID=""
    if [ -e "$ROOT/build/dev-restart" ]; then
        rm -f "$ROOT/build/dev-restart"
        echo "--- restarting after rebuild"
        continue
    fi
    break
done
