# Open Revo for Linux

[Русский](README.ru.md) · **English** · [简体中文](README.zh.md)

Open Revo controls performance modes, battery charging and keyboard settings on
MECHREVO laptops built on the Uniwill / TongFang platform. It includes a Qt 6
desktop app with a tray menu, a command-line client and a system daemon.

The app and tray menu follow the system language by default. Russian and
Chinese locales use Russian and Simplified Chinese respectively. All other
locales use English. Choose **System → Interface language** to override this
or select **System default** to follow the desktop again. Changes take effect
immediately. The CLI and daemon logs always use English.

[Download the latest release](https://github.com/AbyssMoon/open-revo-linux/releases/latest) ·
[Supported models](#supported-models) · [Installation](#installation) ·
[Command line](#command-line) · [Report a model](#report-a-model)

| Performance | Battery | Keyboard |
|---|---|---|
| ![Performance modes](docs/screenshots/performance.png) | ![Battery profiles](docs/screenshots/battery.png) | ![Keyboard settings](docs/screenshots/keyboard.png) |

## Supported models

Check the board and BIOS strings before installing. Laptops sold under the same
name can have different firmware.

```sh
cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version,ec_firmware_release}
```

| MECHREVO model | Board | Supported BIOS / EC | Support |
|---|---|---|---|
| [WUJIE 15X](#wujie-15x) (无界15X, Ryzen 7 8845HS) | `WUJIE15-GX5HRXG` | Any | Three modes, charge limits, keyboard, fans and power settings |
| [WUJIE 15X PRO](#wujie-15x-pro) (Ryzen AI 9 365 / 9 H 365) | `WUJIE Series-X5SP4NAG` | Any with driver 4.25.0.7 or later | Three modes, RGB, monitoring and firmware charging profiles |
| [KUANGSHI Series](#kuangshi) (Core i9-14900HX, RTX 5070 Ti Laptop) | `KUANGSHI-JIGUANG Series-X6xx57TW` | `N.1.15MRO07` | Three modes and firmware charging profiles |

### WUJIE 15X

The driver matches the board regardless of BIOS and EC versions. We tested
BIOS `N.1.14MRO50` with EC 2.12. On AC power (100 W USB-C PD), the CPU sustained 25 W in Office, 45 W in Balanced
and 65 W in Turbo. For roughly the first 50 seconds it reached 30, 50 and 70 W
respectively. These measurements apply only to this board. Battery operation
has not been tested.

The three charging presets select 100%, 80% and 60%. Use `openrevo limit 70` for
a custom threshold between 40% and 100%, or `openrevo limit off` to remove it.
Charge limits were tested on AC power and after reboot. Their behaviour after
suspend or a full shutdown remains unverified.

### WUJIE 15X PRO

Open Revo 0.4.3 ships driver 4.25.0.7, which enables all three modes on MECHREVO laptops with the exact
board name `WUJIE Series-X5SP4NAG`, regardless of BIOS and EC versions.
Driver 4.25.0.5 in the official 0.4.2 release requires BIOS `N.1.20MRO17`.

- **N.1.10MRO07, EC 1.3.** On 100 W USB-C PD the CPU sustained 25, 45 and
  65 W in Office, Balanced and Turbo. On battery it sustained 25, 35 and 54 W.
  We also tested fan control, keyboard backlight settings, Fn Lock, firmware
  charging profile selection and settings restoration after suspend and reboot.
  On Fedora 45, we verified RPM installation, the DKMS build, automatic daemon
  startup and the tray icon at KDE login.
- **N.1.20MRO17, EC 1.20.** The owner verified RGB, monitoring and switching
  from Balanced to Office and back while idle on AC power.

The GUI and CLI show measurements for this board. Power may vary with firmware.
Percentage limits are unavailable on the PRO. Charging profiles depend on
firmware support. See the [hardware notes](docs/HARDWARE.md#15x-pro).

If you enabled the 0.4.0 experiment, remove the line
`options tuxedo_io experimental_x5sp4nag=1` you added under `/etc/modprobe.d/`.
Reboot and check that `openrevo status` reports `3 modes`.

### KUANGSHI

Version 0.4.2 enables Office, Balanced and Turbo on the board and BIOS listed
above. After upgrading, reboot and look for `tuxedo_io (3 modes)` in
`openrevo status`. No module parameter is required.

Select a profile on the **Battery** tab or run one of these commands.

| Firmware profile | Command | Typical use |
|---|---|---|
| Full charge | `openrevo charge high_capacity` | Before travelling |
| Balanced | `openrevo charge balanced` | Alternating between battery and AC |
| Stationary | `openrevo charge stationary` | Usually plugged in |

The firmware determines how much the battery charges. The profiles have no
verified percentage equivalents on this model. `openrevo limit` returns an
error and leaves the selected profile unchanged. Battery cycle and voltage
readings through the EC memory window were unavailable on the reported unit.

The owner tested all three performance modes, charging profiles, fan monitoring,
keyboard backlight and Fn Lock on a locally modified 0.4.0 with EC 1.11.
The 0.4.2 driver enables mode selection without the extra fan curve writes in
that build. Mode switching and cooling with the release driver still need
verification on the laptop. See the [hardware notes](docs/HARDWARE.md#kuangshi)
for the measurements.

## Features

Available controls depend on the board and firmware.

- Switch modes in the app, from the tray menu or with a keyboard shortcut bound
  to a CLI command. The daemon saves the selection and attempts to restore it at
  startup and after resume.
- Switch languages without restarting. The app remembers your preference in
  `$XDG_CONFIG_HOME/openrevo/gui.json` (usually `~/.config/openrevo/gui.json`).
- Choose a charging profile, set keyboard brightness and colour, and toggle Fn Lock.
- On supported hardware, run fans at maximum speed, power USB ports while the
  laptop is off or boot when AC power is connected.
- Monitor CPU power, frequency and temperature, fan speeds, battery capacity,
  wear, cycles and charging voltage where sensors are available.

## Installation

Download the appropriate x86-64 file from
[Releases](https://github.com/AbyssMoon/open-revo-linux/releases/latest).
Run the install command in the directory containing the downloaded package.
Remove any existing `tuxedo-drivers`, `tuxedo-drivers-dkms` or
`mechrevo-drivers-dkms` packages first. They supply modules with the same names.

### Fedora

The driver is built in CI on Fedora 44 and 45.

```sh
sudo dnf install ./openrevo-*.rpm
```

### Ubuntu 24.04+, Debian 13+ and Linux Mint 22+

```sh
sudo apt install ./openrevo_*_amd64.deb
```

### After installation

Reboot to load the new driver. Open **Open Revo** from the applications menu
or run `openrevo status`. View the daemon log with `journalctl -u openrevod`.

Both packages install the app and Qt under `/opt/openrevo`, the `openrevo` and
`openrevo-gui` commands, the `openrevod.service` system service and a tray
autostart entry. DKMS builds six modules from `/usr/src/openrevo-drivers-*`
for each new kernel. The package configures module loading and blacklists
the conflicting `uniwill_laptop` module.

To uninstall, use `sudo dnf remove openrevo` or `sudo apt remove openrevo`.
Settings remain in `/var/lib/openrevo`. On Debian-based systems,
`sudo apt purge openrevo` also removes the settings.

### Portable build

The portable archive bundles Qt. For real hardware, install the kernel headers
matching `uname -r`, GCC and Make. The driver build is local to the extracted
directory. To preview the UI without loading drivers or using root, run
`./run.sh --mock` immediately after extraction.

```sh
tar xf openrevo-portable.tar.xz
cd openrevo-portable
./build-driver.sh     # Repeat after each kernel update
./run.sh probe        # Load the driver if needed and read its status
./run.sh              # Start the daemon with sudo and open the app
```

Quit through the tray menu. The log is in `state/daemon.log`. The launcher
prefers an installed driver if one is present.


### DKMS troubleshooting

If `/dev/tuxedo_io` or the daemon socket is missing, check the running kernel,
driver and compiler.

```sh
uname -r
dkms status
grep '^CONFIG_CC_VERSION_TEXT=' "/lib/modules/$(uname -r)/build/.config"
```

If the build directory is missing, install matching kernel headers. For Ubuntu
Mainline kernels, use the headers from the same build. The build script picks
the versioned GCC requested by the kernel without changing the system compiler.
For example, if it asks for GCC 15 and your repositories provide it, run
`sudo apt install gcc-15` followed by `sudo dpkg --configure -a`.
Otherwise use a kernel with available headers and compiler packages.

Retry the build with the installed driver version from the directory name
`/usr/src/openrevo-drivers-*`. For driver 4.25.0.7, run
`sudo /opt/openrevo/libexec/dkms-setup.sh install 4.25.0.7`.
Check the DKMS log path printed on failure. For the portable build, rerun
`./build-driver.sh`.

### Secure Boot

With Secure Boot enabled, the kernel needs to trust the module signing key.
If DKMS signed your modules and its key is not enrolled, use the command for
your distribution. Ubuntu may already prompt you during installation.

```sh
# Ubuntu / Debian
sudo mokutil --import /var/lib/shim-signed/mok/MOK.der
# Fedora
sudo mokutil --import /var/lib/dkms/mok.pub
```

Choose a one-time password, reboot, select **Enroll MOK** in MOK Manager and
enter the password. Check `ls /dev/tuxedo_io` after boot. Locally built portable
modules require separate signing with an enrolled key.

## Command line

The CLI talks to the system daemon. Each example below is a separate action.
Use `openrevo status` to read back the current settings.

| Command | Options and effect |
|---|---|
| `openrevo status` | Show board, firmware, modes, charging and sensors |
| `openrevo perf balanced` | Select `office`, `balanced` or `turbo` |
| `openrevo charge stationary` | Choose `high_capacity`, `balanced` or `stationary` |
| `openrevo limit 70` | WUJIE 15X (GX5HRXG) only, 40–100 or `off` |
| `openrevo fanmax on` | `on`, `off` or `toggle` |
| `openrevo kbd 2` | Brightness 0–4 where supported, or `on`, `off`, `toggle` |
| `openrevo kbd color blue` | White, red, orange, yellow, green, cyan, blue, purple or RRGGBB |
| `openrevo usbcharge on` | USB power while shut down, `on` or `off` |
| `openrevo acboot off` | Boot on AC connection, `on` or `off` |
| `openrevo fnlock toggle` | `on`, `off` or `toggle` |
| `openrevo reapply` | Restore saved settings |
| `sudo openrevo probe` | Read the driver directly without the daemon |

## Build from source

Install `curl`, Python 3 with venv support, GCC, G++, Make and the system
`libGL` library. The setup script installs Rust and Qt 6.8.3 under
`.toolchain/` in the repository. Run `source env.sh` in each new shell.

```sh
./scripts/setup-toolchain.sh
source env.sh
cargo build --workspace --locked
cargo test --workspace --locked
./scripts/build-driver.sh       # Requires headers for the running kernel
```

For development, `env.sh` can also use system Qt 6 if local Qt is absent.
Use `qt6-qtbase-devel qt6-qtdeclarative-devel qt6-linguist` on Fedora or
`qt6-base-dev qt6-declarative-dev qt6-l10n-tools` on Ubuntu and Debian. Packaging requires
the bundled Qt toolchain.

```sh
./scripts/make-portable.sh      # dist/openrevo-portable.tar.xz
./scripts/make-rpm.sh           # Requires rpmbuild
./scripts/make-deb.sh           # Requires dpkg-deb
```

To try the application with a simulated WUJIE 15X, run the daemon in the
background and launch the app in the same shell.

```sh
export OPENREVO_SOCKET="$XDG_RUNTIME_DIR/openrevo-dev.sock"
./target/debug/openrevod --mock --socket "$OPENREVO_SOCKET" --state "$XDG_RUNTIME_DIR/openrevo-dev.json" &
./target/debug/openrevo-gui
```

## Report a model

With the package installed, run the following read-only checks.

```sh
sudo openrevo probe
uname -r
cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version,ec_firmware_release}
```

For the portable build use `./run.sh probe` instead of `sudo openrevo probe`.
[Open an issue](https://github.com/AbyssMoon/open-revo-linux/issues/new) with
the output, distribution, Open Revo version and which controls work. Remove
serial numbers and other identifying details before posting. If the driver
reports zero modes, include the EC version if available. Fan and charging
registers vary across boards.

## Project layout and documentation

- `crates/openrevo-core` handles firmware values, sysfs, ioctl, IPC and simulation.
- `crates/openrevod` runs the privileged daemon and restores settings.
- `crates/openrevo-cli` and `crates/openrevo-gui` provide the CLI and Qt/QML app.
- `third_party/tuxedo-drivers` contains the driver subset and patches.
  `scripts/update-driver.sh` regenerates it from upstream.

Further reading in Russian includes the [development guide](docs/DEVELOPMENT.md),
[hardware notes](docs/HARDWARE.md), [platform research](docs/RESEARCH.md) and
[contributing guide](CONTRIBUTING.md).

## Credits and licence

Open Revo is inspired by [micontrol-linux](https://github.com/AbyssMoon/micontrol-linux).
The vendor check comes from [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms).
WUJIE 15X power settings are based on [OpenRevo for Windows](https://github.com/faintonce/open-revo).
Charge limit research comes from [w568w](https://gist.github.com/w568w/957976b59906e0ce5d6c13ad342e1593)
and the EC register maps from [mech-forza-control](https://github.com/minortex/mech-forza-control)
and [ec_reverse](https://github.com/minortex/ec_reverse).

Open Revo is licensed under GNU GPL v3 or later. The bundled
[tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers)
are © TUXEDO Computers and licensed under GNU GPL v2.

This project is independent of MECHREVO, TongFang and TUXEDO. Use at your own risk.
