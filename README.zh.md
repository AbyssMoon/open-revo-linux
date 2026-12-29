# Open Revo Linux 版

[Русский](README.ru.md) · [English](README.md) · **简体中文**

Open Revo 用于控制基于 Uniwill / TongFang 平台的 MECHREVO 笔记本的性能模式、电池充电和键盘设置。在 Windows 下，这些功能由厂商的 ControlCenter 提供。项目包含一个带托盘菜单的 Qt 6 桌面应用、一个命令行客户端和一个系统守护进程。

窗口和托盘菜单默认跟随系统语言。俄语和中文环境分别使用俄语和简体中文，其他语言环境使用英语。可在“系统 → 界面语言”中手动选择语言，或选择“跟随系统”恢复自动设置。更改立即生效并会被记住。命令行输出和守护进程日志始终使用英语。下列命令在任何桌面语言下都可使用。

[下载最新版本](https://github.com/AbyssMoon/open-revo-linux/releases/latest) ·
[支持的机型](#支持的机型) · [安装](#安装) ·
[命令行](#命令行) · [报告机型](#检查并反馈机型)

| 性能 | 电池 | 键盘 |
|---|---|---|
| ![性能模式](docs/screenshots/performance.png) | ![电池配置](docs/screenshots/battery.png) | ![键盘设置](docs/screenshots/keyboard.png) |

## 支持的机型

安装前请先检查主板和 BIOS 字符串。以同一名称销售的笔记本可能搭载不同固件。

```sh
cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version,ec_firmware_release}
```

| MECHREVO 机型 | 主板 | 支持的 BIOS / EC | 支持情况 |
|---|---|---|---|
| [无界 15X](#无界-15x)（WUJIE 15X，Ryzen 7 8845HS） | `WUJIE15-GX5HRXG` | 任意 | 三种模式、充电上限、键盘、风扇与电源设置 |
| [无界 15X PRO](#无界-15x-pro)（WUJIE 15X PRO，Ryzen AI 9 365 / 9 H 365） | `WUJIE Series-X5SP4NAG` | 任意，需驱动 4.25.0.7 或更高版本 | 三种模式、RGB、监控与固件充电配置 |
| [旷世 KUANGSHI](#旷世-kuangshi)（Core i9-14900HX，RTX 5070 Ti Laptop） | `KUANGSHI-JIGUANG Series-X6xx57TW` | `N.1.15MRO07` | 三种模式与固件充电配置 |

### 无界 15X

驱动仅按主板匹配，与 BIOS 和 EC 版本无关。我们测试了 BIOS `N.1.14MRO50` 与 EC 2.12。在交流电源（100 W USB-C PD）下，CPU 在 `Office`、`Balanced` 和 `Turbo` 模式下的持续功耗分别为 25 W、45 W 和 65 W；最初约 50 秒内可分别达到 30 W、50 W 和 70 W。这些数据仅适用于本主板。电池供电尚未测试。

三个充电预设分别对应 100%、80% 和 60%。需要自定义 40%–100% 之间的阈值时，使用 `openrevo limit 70`；使用 `openrevo limit off` 可取消限制。充电上限已在交流供电和重启后测试，睡眠或完全关机后的行为尚未验证。

### 无界 15X PRO

Open Revo 0.4.3 附带驱动 4.25.0.7，可在主板名恰为 `WUJIE Series-X5SP4NAG` 的 MECHREVO 笔记本上启用全部三种模式，不受 BIOS 和 EC 版本限制。官方 0.4.2 版本中的驱动 4.25.0.5 需要 BIOS `N.1.20MRO17`。

- **N.1.10MRO07，EC 1.3。** 在 100 W USB-C PD 下，CPU 在 `Office`、`Balanced` 和 `Turbo` 模式下的持续功耗为 25 W、45 W 和 65 W；电池供电时为 25 W、35 W 和 54 W。我们还测试了风扇控制、键盘背光设置、Fn Lock、固件充电配置的选择，以及睡眠和重启后的设置恢复。在 Fedora 45 上，我们验证了 RPM 安装、DKMS 构建、守护进程自动启动，以及 KDE 登录时的托盘图标。
- **N.1.20MRO17，EC 1.20。** 机主验证了 RGB、监控，以及交流供电空闲时在 `Balanced` 与 `Office` 之间来回切换。

GUI 和 CLI 中的功耗数据来自本主板的实测，仅供参考；其他固件下可能有所不同。PRO 不支持百分比充电上限。固件充电配置是否可用取决于固件。详见[硬件说明](docs/HARDWARE.md#15x-pro)。

如果启用过 0.4.0 的试验选项，请删除你在 `/etc/modprobe.d/` 下添加的 `options tuxedo_io experimental_x5sp4nag=1` 一行。重启后检查 `openrevo status` 是否报告 `3 modes`（三种模式）。

### 旷世 KUANGSHI

0.4.2 版在上表列出的主板和 BIOS 上启用 `Office`、`Balanced` 和 `Turbo`。升级后请重启，并在 `openrevo status` 中确认出现 `tuxedo_io (3 modes)`。无需设置任何模块参数。

在 **电池**标签页中选择固件配置，或运行下列命令。

| 固件配置 | 命令 | 典型用途 |
|---|---|---|
| 充满 | `openrevo charge high_capacity` | 出行前 |
| 均衡 | `openrevo charge balanced` | 在电池与交流供电之间交替使用 |
| 始终接电源 | `openrevo charge stationary` | 通常连接电源使用 |

具体充到多少由固件决定。本机型上这些配置没有经过验证的百分比对应关系。`openrevo limit` 会返回错误，并保持已选配置不变。在报告的机器上，无法通过 EC 内存窗口读取电池循环次数和充电电压。

机主在本地修改过的 0.4.0（EC 1.11）上测试了全部三种性能模式、充电配置、风扇监控、键盘背光和 Fn Lock。0.4.2 驱动可以在不进行该版本额外风扇曲线写入的情况下启用模式选择。发布版驱动在笔记本上的模式切换与散热表现仍有待验证。相关测量见[硬件说明](docs/HARDWARE.md#kuangshi)。

对于其他机型，请参阅[检查并反馈机型](#检查并反馈机型)。

## 功能特性

可用的控制项取决于主板和固件。

- 在应用、托盘菜单中切换模式，或将 CLI 命令绑定到键盘快捷键。守护进程会保存选择，并在启动和唤醒后尝试还原。
- 在“系统”页切换俄文、英文和中文界面，选择会被记住。
- 选择充电配置、设置键盘背光亮度与颜色，以及切换 Fn Lock。
- 在支持的硬件上，让风扇全速运转、在关机时为 USB 端口供电，或在接通电源时自动开机。
- 在传感器可用时监控 CPU 功耗、频率和温度、风扇转速、电池容量、损耗、循环次数与充电电压。
- 系统托盘图标：提示中显示模式和状态，右键菜单可切换模式。

## 工作原理

所有控制都通过带有 Open Revo 补丁的 [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) 实现。可用功能取决于主板和固件。软件包会安装六个模块，由 DKMS 针对每个新内核重新构建。EC 寄存器、ioctl 与实测数据等细节见 [docs/HARDWARE.md](docs/HARDWARE.md)。

## 安装

从 [Releases](https://github.com/AbyssMoon/open-revo-linux/releases/latest) 下载适合的 x86-64 文件。在存放下载包的目录中运行安装命令。请先移除现有的 `tuxedo-drivers`、`tuxedo-drivers-dkms` 或 `mechrevo-drivers-dkms` 软件包，因为它们提供的模块名称相同。

### Fedora

驱动在 CI 中针对 Fedora 44 和 45 构建。

```sh
sudo dnf install ./openrevo-*.rpm      # 会自动安装 dkms 和 kernel-devel
```

### Ubuntu 24.04+、Debian 13+ 与 Linux Mint 22+

```sh
sudo apt install ./openrevo_*_amd64.deb   # 会自动安装 dkms 和内核头文件
```

### 安装之后

重启以加载新驱动。从应用菜单打开 **Open Revo**，或运行 `openrevo status`。使用 `journalctl -u openrevod` 查看守护进程日志。

两个软件包都会把应用和 Qt 安装到 `/opt/openrevo`，并安装 `openrevo` 与 `openrevo-gui` 命令、`openrevod.service` 系统服务以及托盘自启动项。DKMS 会从 `/usr/src/openrevo-drivers-*` 为每个新内核构建六个模块。软件包会配置模块加载，并将冲突的 `uniwill_laptop` 模块加入黑名单。

卸载请使用 `sudo dnf remove openrevo` 或 `sudo apt remove openrevo`。设置保留在 `/var/lib/openrevo`。在 Debian 系系统上，`sudo apt purge openrevo` 会连同设置一起删除。

#### 软件包安装的文件

- `/opt/openrevo` — 应用及随附的 Qt 6
- `/usr/src/openrevo-drivers-*` — 供 DKMS 使用的驱动源码
- `/usr/lib/modules-load.d/openrevo.conf` — 模块加载配置
- `/usr/lib/modprobe.d/openrevo.conf` — 将 `uniwill_laptop` 加入黑名单
- 应用菜单项
- `/etc/xdg/autostart/openrevo.desktop` — 自动启动（`openrevo-gui --tray`）
- `openrevo` 与 `openrevo-gui` 命令

### 便携版

便携版压缩包自带 Qt。在真实硬件上使用时，需要安装与 `uname -r` 匹配的内核头文件、GCC 和 Make。驱动在解压目录内构建。若只想预览界面而不加载驱动、也不使用 root，解压后立即	运行 `./run.sh --mock`。

```sh
tar xf openrevo-portable.tar.xz
cd openrevo-portable
./build-driver.sh     # 每次内核更新后重复执行
./run.sh probe        # 必要时加载驱动并读取状态
./run.sh              # 用 sudo 启动守护进程并打开应用
```

通过托盘菜单退出。日志位于 `state/daemon.log`。如果系统已安装驱动，启动脚本会优先使用它。

### DKMS 疑难排查

如果缺少 `/dev/tuxedo_io` 或守护进程套接字，请检查正在运行的内核、驱动和编译器。

```sh
uname -r
dkms status
grep '^CONFIG_CC_VERSION_TEXT=' "/lib/modules/$(uname -r)/build/.config"
```

如果构建目录不存在，请安装与当前内核匹配的头文件。对于 Ubuntu Mainline 内核，请使用同一构建版本的头文件。构建脚本会按内核要求选择带版本号的 GCC，而不会更改系统编译器。例如，如果内核要求 GCC 15 且你的软件源中提供了它，请运行 `sudo apt install gcc-15`，然后运行 `sudo dpkg --configure -a`。否则请改用头文件和编译器软件包都可用的内核。

请使用 `/usr/src/openrevo-drivers-*` 目录名中的驱动版本重试构建。对于驱动 4.25.0.7，运行 `sudo /opt/openrevo/libexec/dkms-setup.sh install 4.25.0.7`。失败时请查看安装程序输出的 DKMS 日志路径。使用便携版时，请重新运行 `./build-driver.sh`。

### Secure Boot

启用 Secure Boot 后，内核必须信任模块签名密钥。如果 DKMS 已为你的模块签名，但密钥尚未注册，请使用相应发行版的命令。Ubuntu 可能在安装过程中就已提示你。

```sh
# Ubuntu / Debian
sudo mokutil --import /var/lib/shim-signed/mok/MOK.der
# Fedora
sudo mokutil --import /var/lib/dkms/mok.pub
```

设置一次性密码，重启，在 MOK Manager 中选择 **Enroll MOK** 并输入密码。启动后检查 `ls /dev/tuxedo_io`。本地构建的便携模块需要另外使用已注册的密钥签名。

## 命令行

CLI 与系统守护进程通信。下面每个示例都是一个独立操作。使用 `openrevo status` 读回当前设置。

| 命令 | 选项与作用 |
|---|---|
| `openrevo status` | 显示主板、固件、模式、充电和传感器信息 |
| `openrevo perf balanced` | 选择 `office`、`balanced` 或 `turbo` |
| `openrevo charge stationary` | 选择 `high_capacity`、`balanced` 或 `stationary` |
| `openrevo limit 70` | 仅限无界 15X（GX5HRXG），取值为 40–100 或 `off` |
| `openrevo fanmax on` | `on`、`off` 或 `toggle` |
| `openrevo kbd 2` | 在受支持的机型上设置亮度 0–4，或使用 `on`、`off`、`toggle` |
| `openrevo kbd color blue` | white、red、orange、yellow、green、cyan、blue、purple 或 RRGGBB |
| `openrevo usbcharge on` | 关机时 USB 供电，`on` 或 `off` |
| `openrevo acboot off` | 接通电源时开机，`on` 或 `off` |
| `openrevo fnlock toggle` | `on`、`off` 或 `toggle` |
| `openrevo reapply` | 恢复已保存的设置 |
| `sudo openrevo probe` | 不经过守护进程直接读取驱动 |

## 从源码构建

安装 `curl`、支持 venv 的 Python 3、GCC、G++、Make 和系统 `libGL` 库。安装脚本会把 Rust 和 Qt 6.8.3 安装到仓库内的 `.toolchain/`。每打开一个新的 shell 都需要执行 `source env.sh`。

```sh
./scripts/setup-toolchain.sh
source env.sh
QMAKE=/usr/bin/qmake6 cargo build --workspace --locked
QMAKE=/usr/bin/qmake6 cargo test --workspace --locked
./scripts/build-driver.sh       # 需要当前内核的头文件
```

开发时，如果本地没有 Qt，`env.sh` 也可以使用系统 Qt 6。Fedora 上可安装 `qt6-qtbase-devel qt6-qtdeclarative-devel qt6-linguist`，Ubuntu 和 Debian 上可安装 `qt6-base-dev qt6-declarative-dev qt6-l10n-tools`。打包则需要随附的 Qt 工具链。

```sh
./scripts/make-portable.sh      # 生成 dist/openrevo-portable.tar.xz
./scripts/make-rpm.sh           # 需要 rpmbuild
./scripts/make-deb.sh           # 需要 dpkg-deb
```

如需使用模拟的无界 15X 试用应用，请让守护进程在后台运行，并在同一 shell 中启动应用。

```sh
export OPENREVO_SOCKET="$XDG_RUNTIME_DIR/openrevo-dev.sock"
./target/debug/openrevod --mock --socket "$OPENREVO_SOCKET" --state "$XDG_RUNTIME_DIR/openrevo-dev.json" &
./target/debug/openrevo-gui
```

## 检查并反馈机型

安装软件包后，运行以下只读检查。

```sh
sudo openrevo probe
uname -r
cat /sys/class/dmi/id/{sys_vendor,product_name,board_name,bios_version,ec_firmware_release}
```

使用便携版时，请以 `./run.sh probe` 代替 `sudo openrevo probe`。[提交 issue](https://github.com/AbyssMoon/open-revo-linux/issues/new) 时，请附上这些输出、发行版、Open Revo 版本以及哪些控制可用。发布前请移除序列号和其他身份信息。如果驱动报告 0 种模式，请尽可能附上 EC 版本。风扇和充电寄存器因主板而异。

### 从源码手动检查

未安装软件包时，可以用以下命令加载并检查驱动：

```sh
./scripts/build-driver.sh
sudo insmod build/driver/tuxedo_compatibility_check/tuxedo_compatibility_check.ko
sudo modprobe -a led_class_multicolor sparse_keymap
sudo insmod build/driver/tuxedo_keyboard.ko
sudo insmod build/driver/uniwill_wmi.ko
sudo insmod build/driver/tuxedo_io/tuxedo_io.ko
cargo build -p openrevo-cli && sudo ./target/debug/openrevo probe   # 只读
```

未经检查寄存器，请不要把其他主板的充电或风扇设置套用到你的机型。

## 项目结构与文档

- `crates/openrevo-core` 处理固件值、sysfs、ioctl、IPC 和模拟。
- `crates/openrevod` 运行特权守护进程并恢复设置。
- `crates/openrevo-cli` 与 `crates/openrevo-gui` 提供 CLI 和 Qt/QML 应用。
- `third_party/tuxedo-drivers` 包含驱动子集和补丁；`scripts/update-driver.sh` 会从上游重新生成这些内容。

以下文档目前为俄语：

- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — 架构、IPC、调试、驱动与发布
- [docs/HARDWARE.md](docs/HARDWARE.md) — 驱动、EC 寄存器、测量数据与待解决问题
- [docs/RESEARCH.md](docs/RESEARCH.md) — 同一平台（WUJIE 14XA）的社区研究：发现了什么，以及哪些可以借鉴
- [CONTRIBUTING.md](CONTRIBUTING.md) — 如何检查自己的机型并提交数据

## 致谢与许可

Open Revo 受到 [micontrol-linux](https://github.com/AbyssMoon/micontrol-linux) 的启发。厂商检查来自 [mechrevo-drivers-dkms](https://aur.archlinux.org/packages/mechrevo-drivers-dkms)。无界 15X 的功耗设置基于 [OpenRevo for Windows](https://github.com/faintonce/open-revo)。充电上限的研究来自 [w568w](https://gist.github.com/w568w/957976b59906e0ce5d6c13ad342e1593)，EC 寄存器映射来自 [mech-forza-control](https://github.com/minortex/mech-forza-control) 和 [ec_reverse](https://github.com/minortex/ec_reverse)（minortex），这些内容在 WUJIE 14XA 上逆向得出。

Open Revo 以 GNU GPL v3 或更高版本授权。随附的 [tuxedo-drivers](https://gitlab.com/tuxedocomputers/development/packages/tuxedo-drivers) 版权归 © TUXEDO Computers 所有，以 GNU GPL v2 授权。

本项目与 MECHREVO、TongFang 和 TUXEDO 无关。使用风险自负。
