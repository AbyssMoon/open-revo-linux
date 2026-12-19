#!/bin/sh
# Общая часть установки пакета (RPM %post и deb postinst):
#   dkms-setup.sh install ВЕРСИЯ  — собрать драйвер под все ядра с заголовками,
#                                   убрать старые версии, перезагрузить модули;
#   dkms-setup.sh remove ВЕРСИЯ   — выгрузить модули и удалить драйвер из DKMS.
# Лежит в /opt/openrevo/libexec, чтобы спек и deb не расходились.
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
        # Сначала собрать. При ошибке не удалять старые модули и не трогать демон.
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
                echo "openrevo: ошибка сборки для $kernel. Проверьте компилятор и журнал DKMS:" >&2
                for log in /var/lib/dkms/"$NAME"/"$VER"/build/make.log /var/lib/dkms/"$NAME"/"$VER"/"$kernel"/*/log/make.log; do
                    [ -f "$log" ] || continue
                    echo "$log" >&2
                    tail -n 25 "$log" >&2
                done
                failed=1
            fi
        done
        if [ -z "$ready" ]; then
            echo "openrevo: нет собранных модулей. Проверьте заголовки ядра и ошибки выше." >&2
            exit 1
        fi
        for kernel in $ready; do
            dkms install -m "$NAME" -v "$VER" -k "$kernel" --force || exit 1
        done
        case " $ready " in
            *" $running "*) ;;
            *) echo "openrevo: для текущего ядра $running драйвер не установлен. Проверьте /lib/modules/$running/build и журнал сборки." >&2
               exit 1 ;;
        esac
        if [ -z "$failed" ]; then
            for v in $(dkms status -m "$NAME" 2>/dev/null | sed -n "s|^$NAME/\([^,:]*\)[,:].*|\1|p" | sort -u); do
                [ "$v" = "$VER" ] || dkms remove -m "$NAME" -v "$v" --all || true
            done
        fi
        # Загруженные модули могли остаться от прошлой версии. Демон держит
        # /dev/tuxedo_io открытым, и tuxedo_io не выгрузится — останавливаем
        # демон на это время. uniwill_wmi при загрузке системы подтягивает udev
        # по WMI-устройству, а после выгрузки — нет, поэтому грузим его явно.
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
        echo "использование: $0 install|remove ВЕРСИЯ" >&2
        exit 2
        ;;
esac
