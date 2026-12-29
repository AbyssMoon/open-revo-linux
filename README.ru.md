# Open Revo для Linux

**Русский** · [English](README.md) · [简体中文](README.zh.md)

Режимы производительности, профиль заряда батареи и Fn Lock для ноутбуков MECHREVO на
платформе Uniwill / TongFang — то, что в Windows делает фирменный ControlCenter.
Rust + Qt 6 / QML, по образцу [micontrol-linux](https://github.com/AbyssMoon/micontrol-linux).

*Performance modes, battery charging profile and Fn Lock for MECHREVO (Uniwill / TongFang)
laptops on Linux. Rust + Qt 6.*

По умолчанию окно и меню в трее используют язык системы. Для русской и китайской
локалей доступны русский и упрощённый китайский, для остальных используется
английский. В разделе «Система → Язык интерфейса» можно выбрать язык вручную
или вернуться к варианту «Системный». Выбор применяется сразу и запоминается.
Вывод CLI и журнал демона всегда на английском.

| Производительность | Батарея | Клавиатура |
|---|---|---|
| ![](docs/screenshots/performance.png) | ![](docs/screenshots/battery.png) | ![](docs/screenshots/keyboard.png) |

## Возможности

Набор функций зависит от [модели и прошивки](#поддерживаемые-модели).

- **Режимы производительности** «Офис», «Баланс», «Турбо» — те же, что в ControlCenter.
  На WUJIE 15X от сети CPU получает 25, 45 и 65 Вт (первые ~50 секунд — 30, 50 и 70 Вт).
  Режим сохраняется и восстанавливается после загрузки и сна.
- **Язык интерфейса** — русский, английский или китайский, переключатель в разделе
  «Система»; выбор запоминается.
- **Профиль заряда** — «Полный заряд», «Баланс» и «Всегда от сети». На WUJIE 15X
  (GX5HRXG) это лимиты 100%, 80% и 60%. Команда `openrevo limit` на этой плате
  позволяет выбрать свой порог от 40 до 100%. На KUANGSHI зарядом управляют
  штатные профили прошивки, точный процент задать нельзя.
- **Вентиляторы на максимум** — для долгой тяжёлой нагрузки.
- **Подсветка клавиатуры**: включение, яркость и цвет; настройки возвращаются после загрузки.
- **Питание**: USB при выключенном ноутбуке, включение при подключении зарядки.
- **Fn Lock**.
- **Мониторинг**: потребление, частота и температура CPU, вентиляторы, заряд и износ батареи,
  циклы и напряжение, до которого прошивка заряжает батарею.
- **Значок в трее**: режим и состояние в подсказке, переключение по правому клику.
- **Команда `openrevo`** — всё то же из терминала; удобно вешать на сочетания клавиш.

## Поддерживаемые модели

| Модель | Плата | Поддерживаемые BIOS / EC | Статус |
|---|---|---|---|
| MECHREVO WUJIE 15X (无界15X, Ryzen 7 8845HS) | WUJIE15-GX5HRXG | Любые | Три режима, лимит заряда, подсветка, Fn Lock, вентиляторы и питание¹ |
| MECHREVO WUJIE 15X PRO (Ryzen AI 9 365 / 9 H 365) | WUJIE Series-X5SP4NAG | Любые с драйвером 4.25.0.7 | Три режима, RGB, телеметрия и штатные профили заряда. [Проверенные прошивки](#15x-pro) |
| MECHREVO KUANGSHI Series (Core i9-14900HX, RTX 5070 Ti Laptop) | KUANGSHI-JIGUANG Series-X6xx57TW | N.1.15MRO07 | Три режима и [штатные профили заряда](#kuangshi) |

Почему «здоровье» батареи занижено (на нашем WUJIE 15X EC недозаряжает её на 1 В) — в
[docs/RESEARCH.md](docs/RESEARCH.md#напряжение-заряда-и-износ-батареи).

¹ На WUJIE 15X версии BIOS и EC не ограничивают поддержку. Режимы и лимит заряда
проверены на BIOS `N.1.14MRO50` с EC 2.12 от USB-C PD 100 Вт. Лимит сохранялся после
перезагрузки. Работу от батареи, после сна и полного выключения не проверяли.
[Подробности проверки](docs/HARDWARE.md).

### 15X PRO

С версии 0.4.3 драйвер 4.25.0.7 включает «Офис», «Баланс» и «Турбо» на всех MECHREVO с платой
`WUJIE Series-X5SP4NAG`. Версии BIOS и EC могут быть любыми. В официальной
версии 0.4.2 с драйвером 4.25.0.5 режимы доступны только на BIOS `N.1.20MRO17`.

- **N.1.10MRO07, EC 1.3.** Проверены три режима под нагрузкой от сети и от батареи,
  управление вентиляторами, подсветкой, Fn Lock, выбор штатных профилей заряда
  и восстановление настроек после сна и перезагрузки. На Fedora 45 проверены
  установка RPM, сборка модулей DKMS и автозапуск в KDE. Длительная мощность CPU от USB-C PD 100 Вт
  составила 25, 45 и 65 Вт, от батареи — 25, 35 и 54 Вт соответственно.
- **N.1.20MRO17, EC 1.20.** Владелец проверил RGB, телеметрию и переключение
  «Баланс» → «Офис» → «Баланс» от сети без нагрузки.

Мощность в окне и CLI — ориентир по замерам на этой плате. На другой прошивке
она может отличаться. На PRO нет лимита заряда в процентах. Доступность
штатных профилей определяет прошивка. [Результаты проверки](docs/HARDWARE.md#15x-pro).

При обновлении с 0.4.0 удалите строку `options tuxedo_io experimental_x5sp4nag=1`
из своего файла в `/etc/modprobe.d/`, если добавляли её. Перезагрузитесь и проверьте
`openrevo status` — в строке бэкенда должно быть `3 modes`.

### KUANGSHI

С версии 0.4.2 «Офис», «Баланс» и «Турбо» доступны без дополнительных настроек
на плате `KUANGSHI-JIGUANG Series-X6xx57TW` с BIOS `N.1.15MRO07`.
После обновления перезагрузитесь и проверьте `openrevo status`. Ожидается `3 modes`.

Во вкладке «Батарея» выберите профиль прошивки или выполните одну из команд ниже.

| Профиль | Команда | Когда выбрать |
|---|---|---|
| Полный заряд | `openrevo charge high_capacity` | Перед поездкой |
| Баланс | `openrevo charge balanced` | Если чередуете работу от сети и от батареи |
| Всегда от сети | `openrevo charge stationary` | Если ноутбук обычно подключён к розетке |

Точный порог выбирает прошивка. Команда `openrevo limit` недоступна. У владельца также
не удалось прочитать число циклов и напряжение заряда через окно памяти EC.
[Результаты проверки и границы поддержки](docs/HARDWARE.md#kuangshi).

Для других моделей см. [проверку своей модели](#проверка-своей-модели).

## Как это работает

Управление идёт через [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers)
с патчами Open Revo. Набор функций зависит от платы и прошивки.
Пакет устанавливает шесть модулей, которые DKMS собирает под каждое новое ядро.

Подробности — регистры EC, ioctl, замеры — в [docs/HARDWARE.md](docs/HARDWARE.md).

## Установка

Готовые файлы — на странице [Releases](https://github.com/AbyssMoon/open-revo-linux/releases/latest).
Пакеты ставят демон, который запускается при старте системы, значок в трее при входе в сеанс
и драйвер, который DKMS пересобирает под каждое новое ядро.

> Если стоят `tuxedo-drivers`, `tuxedo-drivers-dkms` или `mechrevo-drivers-dkms`, удалите их:
> они ставят модули с теми же именами.

**Fedora** (`openrevo-<версия>-1.x86_64.rpm`, драйвер проверяется в CI на Fedora 44 и 45):

```sh
sudo dnf install ./openrevo-*.rpm      # подтянет dkms и kernel-devel
sudo dnf remove openrevo               # удалить (настройки в /var/lib/openrevo остаются)
```

**Ubuntu 24.04+, Debian 13+, Linux Mint 22+** (`openrevo_<версия>_amd64.deb`):

```sh
sudo apt install ./openrevo_*_amd64.deb   # подтянет dkms и заголовки ядра
sudo apt remove openrevo                  # удалить; apt purge — вместе с настройками
```

**Другие дистрибутивы** — переносная сборка, в систему ничего не ставит:

```sh
tar xf openrevo-portable.tar.xz && cd openrevo-portable
./build-driver.sh      # один раз после каждого обновления ядра
./run.sh probe         # только чтение: проверить, что драйвер видит ноутбук
./run.sh               # демон (sudo) + окно; выход — через меню в трее
./run.sh --mock        # интерфейс без железа и без root
```

После установки пакета: окно — «Open Revo» в меню приложений, CLI — `openrevo status`,
лог демона — `journalctl -u openrevod`.

### DKMS

Если нет `/dev/tuxedo_io` или демон не создаёт сокет, проверьте сборку под загруженное ядро.

```sh
uname -r
dkms status
grep '^CONFIG_CC_VERSION_TEXT=' "/lib/modules/$(uname -r)/build/.config"
```

Если каталога `build` нет, нужны заголовки именно этого ядра. Для Ubuntu Mainline
установите соответствующие пакеты headers из той же сборки. Сборщик выбирает
версионный GCC из конфигурации ядра, не меняя системный компилятор.
Например, для KDE Neon с ядром `7.1.2-070102-generic` потребовался `gcc-15`.
Только если запрошен именно он и пакет доступен в ваших репозиториях, выполните

```sh
sudo apt install gcc-15
sudo dpkg --configure -a
```

Если пакета нет, используйте ядро с доступными заголовками и компилятором.
Для повторной сборки используйте версию драйвера из имени каталога
`/usr/src/openrevo-drivers-*`. Например, для драйвера 4.25.0.7 выполните
`sudo /opt/openrevo/libexec/dkms-setup.sh install 4.25.0.7`.
При ошибке установщик выводит путь к журналу DKMS. В переносной сборке
после установки компилятора повторите `./build-driver.sh`.

### Secure Boot

С включённым Secure Boot модули загрузятся, только если подписаны ключом из MOK.
DKMS подписывает их сам, но ключ нужно один раз внести в прошивку:

```sh
# Ubuntu / Debian (при установке DKMS может сам предложить это и спросить пароль)
sudo mokutil --import /var/lib/shim-signed/mok/MOK.der
# Fedora
sudo mokutil --import /var/lib/dkms/mok.pub
```

Задайте одноразовый пароль, перезагрузитесь, на синем экране MOK Manager выберите
«Enroll MOK» и введите его. Проверка: `ls /dev/tuxedo_io`.

### Что ставят пакеты

`/opt/openrevo` (программа со встроенным Qt 6), `openrevod.service`,
`/usr/src/openrevo-drivers-*` для DKMS, `/usr/lib/modules-load.d/openrevo.conf`,
`/usr/lib/modprobe.d/openrevo.conf` (чёрный список `uniwill_laptop`), ярлык в меню,
автозапуск `/etc/xdg/autostart/openrevo.desktop` (`openrevo-gui --tray`), команды `openrevo` и
`openrevo-gui`.

## Командная строка

```sh
openrevo status
openrevo perf office|balanced|turbo
openrevo charge high_capacity|balanced|stationary   # профиль заряда
openrevo limit 70            # лимит в процентах на WUJIE 15X (GX5HRXG), off — снять
openrevo fanmax on|off|toggle
openrevo kbd off|on|toggle|0..4   # подсветка клавиатуры
openrevo kbd color blue           # white, red, orange, yellow, green, cyan, blue, purple, RRGGBB
openrevo usbcharge on|off         # USB при выключенном ноутбуке
openrevo acboot on|off            # включаться при подключении зарядки
openrevo fnlock on|off|toggle
sudo openrevo probe          # без демона, только чтение
```

## Сборка из исходников

Тулчейн ставится в `.toolchain/` внутри проекта (Rust через rustup, Qt 6.8.3 через aqtinstall).
Нужны `curl`, `python3`, `gcc`/`g++`, `make` и системная `libGL`.

```sh
./scripts/setup-toolchain.sh
source env.sh
cargo build --workspace
cargo test --workspace

./scripts/build-driver.sh       # → build/driver/*.ko под текущее ядро
./scripts/make-portable.sh      # → dist/openrevo-portable и .tar.xz
./scripts/make-rpm.sh           # → dist/openrevo-*.rpm (нужен rpmbuild)
./scripts/make-deb.sh           # → dist/openrevo_*_amd64.deb (нужен dpkg-deb)
```

Если `download.qt.io` недоступен, у Qt есть зеркала, но aqtinstall сверяет контрольные суммы
только с ним. Для разработки хватит системного Qt 6 — `env.sh` подхватит его сам, если Qt нет
в `.toolchain/`:

```sh
sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel qt6-linguist        # Fedora
sudo apt install qt6-base-dev qt6-declarative-dev qt6-l10n-tools                 # Ubuntu / Debian
```

Пакеты и переносная сборка собираются только со своим Qt (это делает CI).

Разработка без ноутбука MECHREVO:

```sh
export OPENREVO_SOCKET=$XDG_RUNTIME_DIR/openrevo-dev.sock
./target/debug/openrevod --mock --socket $OPENREVO_SOCKET --state /tmp/or-state.json &
./target/debug/openrevo-gui
```

## Проверка своей модели

```sh
./scripts/build-driver.sh
sudo insmod build/driver/tuxedo_compatibility_check/tuxedo_compatibility_check.ko
sudo modprobe -a led_class_multicolor sparse_keymap
sudo insmod build/driver/tuxedo_keyboard.ko
sudo insmod build/driver/uniwill_wmi.ko
sudo insmod build/driver/tuxedo_io/tuxedo_io.ko
cargo build -p openrevo-cli && sudo ./target/debug/openrevo probe   # только чтение
```

Откройте issue с выводом `probe` и `cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version}`.
Если драйвер сообщает 0 режимов, приложите версию EC и результаты проверки.
Не переносите настройки вентиляторов и заряда другой платы без проверки её регистров.

## Устройство

- `crates/openrevo-core` — значения прошивки, доступ к `/dev/tuxedo_io` и sysfs, эмуляция, IPC.
- `crates/openrevod` — демон (root): переключение, сохранение и восстановление настроек.
- `crates/openrevo-cli` — `openrevo`: клиент демона и `probe` для проверки драйвера.
- `crates/openrevo-gui` — интерфейс на QML (cxx-qt) со значком в трее.
- `third_party/tuxedo-drivers` — нужная часть tuxedo-drivers с патчами; обновляется
  `scripts/update-driver.sh`.

## Документация

- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — архитектура, IPC, отладка, драйвер, релиз.
- [docs/HARDWARE.md](docs/HARDWARE.md) — драйвер, регистры EC, замеры, открытые вопросы.
- [docs/RESEARCH.md](docs/RESEARCH.md) — чужие исследования той же платформы (WUJIE 14XA): что нашли и что можно взять.
- [CONTRIBUTING.md](CONTRIBUTING.md) — как проверить свою модель и прислать данные.

## Благодарности

- [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) — © TUXEDO Computers, GPL v2.
- Патч проверки производителя — из AUR [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms).
- Заводские лимиты режимов WUJIE 15X — из [OpenRevo](https://github.com/faintonce/open-revo) для Windows.
- Регистры лимита заряда и обход заводской ошибки — [w568w](https://gist.github.com/w568w/957976b59906e0ce5d6c13ad342e1593),
  карта регистров EC — [mech-forza-control](https://github.com/minortex/mech-forza-control) и
  [ec_reverse](https://github.com/minortex/ec_reverse) (minortex), разобрано на WUJIE 14XA.

## Лицензия

GNU GPL v3 или новее. `third_party/tuxedo-drivers` — GNU GPL v2, © TUXEDO Computers.

Проект не связан с MECHREVO, TongFang и TUXEDO. Используйте на свой страх и риск.
