Open Revo portable build
==============================

Performance modes and battery charging for MECHREVO laptops (Uniwill /
TongFang). Includes Qt 6 and runs without installation.

1. Build the driver for your kernel. Repeat after each kernel update.
   Install kernel headers and a compiler first.
     Fedora:  sudo dnf install kernel-devel gcc make
     Ubuntu:  sudo apt install linux-headers-$(uname -r) build-essential

     ./build-driver.sh

   If the build requires gcc-15, install that compiler and try again.
   You can keep your default GCC version.

2. Check driver support for your laptop (read-only).

     ./run.sh probe

   A mode count of 3 enables mode switching. A count of 0 disables it.
   MECHREVO WUJIE 15X (WUJIE15-GX5HRXG) and 15X PRO (WUJIE Series-X5SP4NAG)
   support all three modes on any BIOS and EC version. Power measurements
   on the 15X PRO used BIOS N.1.10MRO07 and EC 1.3 on AC and battery.
   KUANGSHI (X6xx57TW, BIOS N.1.15MRO07) supports all three modes
   and the high_capacity, balanced and stationary firmware profiles.
   The 15X PRO and KUANGSHI do not support percentage limits.

3. Run the daemon as root (sudo) and open the GUI. Quit via the tray menu.

     ./run.sh

   To emulate a laptop without root privileges, run

     ./run.sh --mock

With Secure Boot enabled, unsigned modules fail to load (Key was rejected
by service). Install the RPM or DEB for DKMS signing or sign the modules
with your own enrolled MOK.

Remove any existing tuxedo-drivers installation without MECHREVO patches.
Otherwise run.sh will load that driver instead of the local build.

Daemon log: state/daemon.log. Project: https://github.com/AbyssMoon/open-revo-linux
