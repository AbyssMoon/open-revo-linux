#!/bin/sh
# Shared installation logic for RPM and DEB packages.
#   dkms-setup.sh install VERSION builds for all kernels with headers,
#       removes old versions and reloads modules.
#   dkms-setup.sh remove VERSION unloads modules and removes the DKMS driver.
# Install under /opt/openrevo/libexec to keep both packages in sync.
NAME=openrevo-drivers
ACTION="$1"
VER="$2"
MODULES="tuxedo_io uniwill_wmi clevo_wmi clevo_acpi tuxedo_keyboard tuxedo_compatibility_check"

unload() {
    for m in $MODULES; do
        modprobe -r "$m" 2>/dev/null || true
    done
}

case "$ACTION" in
    install)
        # Build first. On failure keep the current modules and daemon running.
        if ! dkms status -m "$NAME" -v "$VER" | grep -q .; then
            dkms add -m "$NAME" -v "$VER" || exit 1
        fi
        running=$(uname -r)
        ready=
        failed=
        for k in /lib/modules/*; do
            [ -e "$k/build" ] || continue
            kernel=${k##*/}
            if dkms build -m "$NAME" -v "$VER" -k "$kernel"; then
                ready="$ready $kernel"
            else
                echo "openrevo: build failed for $kernel. Check the compiler and DKMS log." >&2
                for log in /var/lib/dkms/"$NAME"/"$VER"/build/make.log /var/lib/dkms/"$NAME"/"$VER"/"$kernel"/*/log/make.log; do
                    [ -f "$log" ] || continue
                    echo "$log" >&2
                    tail -n 25 "$log" >&2
                done
                failed=1
            fi
        done
        if [ -z "$ready" ]; then
            echo "openrevo: no modules built. Check kernel headers and the errors above." >&2
            exit 1
        fi
        for kernel in $ready; do
            dkms install -m "$NAME" -v "$VER" -k "$kernel" --force || exit 1
        done
        case " $ready " in
            *" $running "*) ;;
            *) echo "openrevo: driver not installed for the running kernel $running. Check /lib/modules/$running/build and the build log." >&2
               exit 1 ;;
        esac
        if [ -z "$failed" ]; then
            for v in $(dkms status -m "$NAME" 2>/dev/null | sed -n "s|^$NAME/\([^,:]*\)[,:].*|\1|p" | sort -u); do
                [ "$v" = "$VER" ] || dkms remove -m "$NAME" -v "$v" --all || true
            done
        fi
        # Stop the daemon before unloading old modules because it holds /dev/tuxedo_io open. Reload
        # uniwill_wmi explicitly because udev only loads it automatically during WMI discovery at boot.
        daemon_was_active=
        if systemctl is-active -q openrevod.service 2>/dev/null; then
            daemon_was_active=1
            systemctl stop openrevod.service || true
        fi
        unload
        for m in tuxedo_keyboard uniwill_wmi tuxedo_io; do
            modprobe "$m" 2>/dev/null || true
        done
        [ -z "$daemon_was_active" ] || systemctl start openrevod.service || true
        ;;
    remove)
        unload
        dkms remove -m "$NAME" -v "$VER" --all >/dev/null 2>&1 || true
        ;;
    *)
        echo "Usage: $0 install|remove VERSION" >&2
        exit 2
        ;;
esac
