//! Firmware access through /dev/tuxedo_io and tuxedo_keyboard sysfs, plus an emulator for development.

use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;

use crate::diagnostic::Diagnostic;
use crate::ec_window::EcWindow;
use crate::protocol::{ChargeLimit, ChargeProfile, ChargeVoltage, KbdBacklight, PerfMode, CHARGE_LIMIT_MAX, CHARGE_LIMIT_MIN, FAN_MAX_BIT};

pub const TUXEDO_IO: &str = "/dev/tuxedo_io";
const PLATFORM: &str = "/sys/devices/platform/tuxedo_keyboard";

#[derive(Debug, Clone)]
pub enum Error {
    /// Missing driver, missing file or failed ioctl.
    Io(Diagnostic),
    /// The driver does not enable this feature on this model.
    Unsupported(Diagnostic),
    /// Firmware accepted the write but the value did not change.
    NotApplied(Diagnostic),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(e) | Error::Unsupported(e) | Error::NotApplied(e) => e.fmt(f),
        }
    }
}

impl Error {
    pub fn into_diagnostic(self) -> Diagnostic {
        match self {
            Self::Io(d) | Self::Unsupported(d) | Self::NotApplied(d) => d,
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait Backend: Send {
    fn describe(&self) -> String;
    /// Raw EC register 0x0751.
    fn perf_mode_raw(&mut self) -> Result<u8>;
    fn set_perf_mode(&mut self, mode: PerfMode) -> Result<()>;
    fn charge_profile(&mut self) -> Result<ChargeProfile>;
    fn set_charge_profile(&mut self, profile: ChargeProfile) -> Result<()>;
    fn fn_lock(&mut self) -> Result<bool>;
    fn set_fn_lock(&mut self, enabled: bool) -> Result<()>;
    /// EC speed for fan 0 or 1, range 0–200.
    fn fan_raw(&mut self, fan: u8) -> Result<u8>;
    /// CPU temperature used for EC fan control in °C.
    fn ec_cpu_temp(&mut self) -> Result<u8>;
    fn charge_limit(&mut self) -> Result<ChargeLimit>;
    /// Write 0x07B9. The EC enforces it only after
    /// [`Backend::unlock_charge_limit`].
    fn set_charge_limit(&mut self, percent: u8) -> Result<()>;
    /// Work around the MECHREVO firmware bug (patch 0003). Activation takes about two seconds.
    fn unlock_charge_limit(&mut self) -> Result<()>;
    /// Maximum fan speed (bit 0x40 in 0x0751).
    fn fan_max(&mut self) -> Result<bool>;
    fn set_fan_max(&mut self, enabled: bool) -> Result<()>;
    fn kbd_backlight(&mut self) -> Result<KbdBacklight>;
    fn set_kbd_brightness(&mut self, brightness: u8) -> Result<()>;
    fn set_kbd_color(&mut self, color: [u8; 3]) -> Result<()>;
    /// Supply USB power while shut down.
    fn usb_powershare(&mut self) -> Result<bool>;
    fn set_usb_powershare(&mut self, enabled: bool) -> Result<()>;
    /// Power on when AC is connected.
    fn ac_auto_boot(&mut self) -> Result<bool>;
    fn set_ac_auto_boot(&mut self, enabled: bool) -> Result<()>;
    /// Battery cycles from the controller via the EC. Sysfs reports zero.
    fn battery_cycles(&mut self) -> Result<u16>;
    /// EC charge target and voltage requested by the battery.
    fn charge_voltage(&mut self) -> Result<ChargeVoltage>;
}

// --- tuxedo_io ---------------------------------------------------------------

// tuxedo_io_ioctl.h declares int32_t*, so ioctl encodes the pointer size (8 bytes on x86_64).
const IOCTL_MAGIC: u64 = 0xEC;
const MAGIC_READ_UW: u64 = IOCTL_MAGIC + 3;
const MAGIC_WRITE_UW: u64 = IOCTL_MAGIC + 4;
const PTR_SIZE: u64 = std::mem::size_of::<*const i32>() as u64;

const fn ior(ty: u64, nr: u64) -> u64 {
    (2 << 30) | (PTR_SIZE << 16) | (ty << 8) | nr
}
const fn iow(ty: u64, nr: u64) -> u64 {
    (1 << 30) | (PTR_SIZE << 16) | (ty << 8) | nr
}

const R_HWCHECK_UW: u64 = ior(IOCTL_MAGIC, 0x06);
const R_UW_FANSPEED: u64 = ior(MAGIC_READ_UW, 0x10);
const R_UW_FANSPEED2: u64 = ior(MAGIC_READ_UW, 0x11);
const R_UW_FAN_TEMP: u64 = ior(MAGIC_READ_UW, 0x12);
const R_UW_MODE: u64 = ior(MAGIC_READ_UW, 0x14);
const R_UW_PROFS_AVAILABLE: u64 = ior(MAGIC_READ_UW, 0x21);
const W_UW_MODE: u64 = iow(MAGIC_WRITE_UW, 0x12);
const W_UW_PERF_PROF: u64 = iow(MAGIC_WRITE_UW, 0x18);
// Patch 0003.
const R_UW_CHARGE_LIMIT: u64 = ior(MAGIC_READ_UW, 0x40);
const R_UW_CHARGE_LIMIT_ACTIVE: u64 = ior(MAGIC_READ_UW, 0x41);
const W_UW_CHARGE_LIMIT: u64 = iow(MAGIC_WRITE_UW, 0x40);
// _IO takes no argument and encodes a zero size.
const W_UW_CHARGE_LIMIT_UNLOCK: u64 = (MAGIC_WRITE_UW << 8) | 0x41;

pub struct TuxedoIo {
    dev: File,
    profiles: i32,
    /// Read-only EC memory window on MECHREVO models.
    ec: Option<EcWindow>,
}

impl TuxedoIo {
    pub fn open() -> Result<Self> {
        let dev = OpenOptions::new().read(true).write(true).open(TUXEDO_IO).map_err(|e| {
            Error::Io(Diagnostic::new(
                "err.driver_missing",
                format!("cannot open {TUXEDO_IO} ({e}): load tuxedo_io or build the driver for this kernel"),
                vec![e.to_string()],
            ))
        })?;
        // These EC addresses are known only for MECHREVO firmware.
        let ec = if crate::sysinfo::SysInfo::read().is_mechrevo() { EcWindow::open().ok() } else { None };
        let mut b = TuxedoIo { dev, profiles: 0, ec };
        if b.read(R_HWCHECK_UW)? != 1 {
            return Err(Error::Io(Diagnostic::new(
                "err.not_uniwill",
                "tuxedo_io could not find a Uniwill interface on this laptop",
                vec![],
            )));
        }
        b.profiles = b.read(R_UW_PROFS_AVAILABLE)?;
        Ok(b)
    }

    /// Enabled mode count. Zero indicates an unlisted board.
    pub fn profiles_available(&self) -> i32 {
        self.profiles
    }

    fn ec_window(&self) -> Result<&EcWindow> {
        self.ec
            .as_ref()
            .ok_or_else(|| Error::Unsupported(Diagnostic::new("err.no_ec_mem", "EC memory window unavailable", vec![])))
    }

    fn read(&mut self, req: u64) -> Result<i32> {
        let mut v: i32 = 0;
        // SAFETY: The driver writes a single int32 via copy_to_user.
        let rc = unsafe { libc::ioctl(self.dev.as_raw_fd(), req as _, &mut v as *mut i32) };
        if rc < 0 {
            return Err(ioctl_error(req));
        }
        Ok(v)
    }

    fn write(&mut self, req: u64, v: i32) -> Result<()> {
        // SAFETY: The driver reads a single int32 via copy_from_user.
        let rc = unsafe { libc::ioctl(self.dev.as_raw_fd(), req as _, &v as *const i32) };
        if rc < 0 {
            return Err(ioctl_error(req));
        }
        Ok(())
    }
}

fn ioctl_error(req: u64) -> Error {
    let e = std::io::Error::last_os_error();
    match e.raw_os_error() {
        // Missing patch 0003 (ENOTTY) or unlisted board (EOPNOTSUPP).
        Some(libc::ENOTTY) | Some(libc::EOPNOTSUPP) => Error::Unsupported(Diagnostic::new(
            "err.ioctl_unsupported",
            format!("ioctl {req:#x}: unsupported on this model ({e})"),
            vec![format!("{req:#x}"), e.to_string()],
        )),
        _ => Error::Io(Diagnostic::plain(format!("ioctl {req:#x}: {e}"))),
    }
}

fn sysfs_read(path: &str) -> Result<String> {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .map_err(|e| Error::Io(Diagnostic::plain(format!("{path}: {e}"))))
}

fn sysfs_write(path: &str, value: &str) -> Result<()> {
    fs::write(path, value).map_err(|e| Error::Io(Diagnostic::plain(format!("{path}: {e}"))))
}

fn charging_profile_path() -> String {
    format!("{PLATFORM}/charging_profile/charging_profile")
}

/// Keyboard LED device, rgb:kbd_backlight or white:kbd_backlight.
fn kbd_led_dir() -> Result<String> {
    let none = || {
        Error::Unsupported(Diagnostic::new("err.no_kbd_led", "no keyboard backlight in /sys/class/leds", vec![]))
    };
    let mut dirs: Vec<String> = fs::read_dir("/sys/class/leds")
        .map_err(|_| none())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(":kbd_backlight"))
        .collect();
    dirs.sort();
    dirs.first().map(|n| format!("/sys/class/leds/{n}")).ok_or_else(none)
}

fn sysfs_bool(path: &str) -> Result<bool> {
    let s = sysfs_read(path).map_err(|_| {
        Error::Unsupported(Diagnostic::new("err.no_path", format!("missing {path}"), vec![path.to_string()]))
    })?;
    Ok(s == "1")
}

fn fn_lock_path() -> String {
    format!("{PLATFORM}/fn_lock")
}

impl Backend for TuxedoIo {
    fn describe(&self) -> String {
        format!("tuxedo_io ({} modes)", self.profiles)
    }

    fn perf_mode_raw(&mut self) -> Result<u8> {
        Ok(self.read(R_UW_MODE)? as u8)
    }

    fn set_perf_mode(&mut self, mode: PerfMode) -> Result<()> {
        // The driver silently ignores writes for unlisted boards.
        if self.profiles < 3 {
            return Err(Error::Unsupported(Diagnostic::new(
                "err.no_modes",
                "driver did not enable modes for this board (a board name patch is required, see docs/HARDWARE.md)",
                vec![],
            )));
        }
        self.write(W_UW_PERF_PROF, mode.ioctl_value())
    }

    fn charge_profile(&mut self) -> Result<ChargeProfile> {
        let path = charging_profile_path();
        let s = sysfs_read(&path).map_err(|_| {
            Error::Unsupported(Diagnostic::new(
                "err.no_charge_profiles",
                "driver does not support charge profiles on this model",
                vec![],
            ))
        })?;
        ChargeProfile::from_name(&s).ok_or_else(|| {
            Error::Io(Diagnostic::new(
                "err.unknown_charge_profile",
                format!("unknown charge profile '{s}'"),
                vec![s],
            ))
        })
    }

    fn set_charge_profile(&mut self, profile: ChargeProfile) -> Result<()> {
        sysfs_write(&charging_profile_path(), profile.name())
    }

    fn fn_lock(&mut self) -> Result<bool> {
        Ok(sysfs_read(&fn_lock_path())? == "1")
    }

    fn set_fn_lock(&mut self, enabled: bool) -> Result<()> {
        sysfs_write(&fn_lock_path(), if enabled { "1" } else { "0" })
    }

    fn fan_raw(&mut self, fan: u8) -> Result<u8> {
        let req = if fan == 0 { R_UW_FANSPEED } else { R_UW_FANSPEED2 };
        Ok(self.read(req)?.clamp(0, 255) as u8)
    }

    fn ec_cpu_temp(&mut self) -> Result<u8> {
        Ok(self.read(R_UW_FAN_TEMP)?.clamp(0, 255) as u8)
    }

    fn charge_limit(&mut self) -> Result<ChargeLimit> {
        Ok(ChargeLimit {
            percent: self.read(R_UW_CHARGE_LIMIT)?.clamp(0, 127) as u8,
            active: self.read(R_UW_CHARGE_LIMIT_ACTIVE)? != 0,
        })
    }

    fn set_charge_limit(&mut self, percent: u8) -> Result<()> {
        self.write(W_UW_CHARGE_LIMIT, percent as i32)
    }

    fn unlock_charge_limit(&mut self) -> Result<()> {
        // SAFETY: _IO takes no argument.
        let rc = unsafe { libc::ioctl(self.dev.as_raw_fd(), W_UW_CHARGE_LIMIT_UNLOCK as _) };
        if rc < 0 {
            return Err(ioctl_error(W_UW_CHARGE_LIMIT_UNLOCK));
        }
        Ok(())
    }

    fn fan_max(&mut self) -> Result<bool> {
        Ok(self.perf_mode_raw()? & FAN_MAX_BIT != 0)
    }

    fn kbd_backlight(&mut self) -> Result<KbdBacklight> {
        let dir = kbd_led_dir()?;
        let num = |f: &str| -> Result<u8> {
            let s = sysfs_read(&format!("{dir}/{f}"))?;
            s.parse().map_err(|_| Error::Io(Diagnostic::plain(format!("{dir}/{f}: «{s}»"))))
        };
        // Only RGB devices expose multi_intensity as R G B.
        let color = sysfs_read(&format!("{dir}/multi_intensity")).ok().and_then(|s| {
            let v: Vec<u8> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            <[u8; 3]>::try_from(v).ok()
        });
        Ok(KbdBacklight { brightness: num("brightness")?, max_brightness: num("max_brightness")?, color })
    }

    fn set_kbd_brightness(&mut self, brightness: u8) -> Result<()> {
        sysfs_write(&format!("{}/brightness", kbd_led_dir()?), &brightness.to_string())
    }

    fn set_kbd_color(&mut self, [r, g, b]: [u8; 3]) -> Result<()> {
        let path = format!("{}/multi_intensity", kbd_led_dir()?);
        if fs::metadata(&path).is_err() {
            return Err(Error::Unsupported(Diagnostic::new("err.single_color", "single-color backlight", vec![])));
        }
        // led-class-multicolor applies the color at the current brightness.
        sysfs_write(&path, &format!("{r} {g} {b}"))
    }

    fn usb_powershare(&mut self) -> Result<bool> {
        sysfs_bool(&format!("{PLATFORM}/usb_powershare/usb_powershare"))
    }

    fn set_usb_powershare(&mut self, enabled: bool) -> Result<()> {
        sysfs_write(&format!("{PLATFORM}/usb_powershare/usb_powershare"), if enabled { "1" } else { "0" })
    }

    fn ac_auto_boot(&mut self) -> Result<bool> {
        sysfs_bool(&format!("{PLATFORM}/ac_auto_boot/ac_auto_boot"))
    }

    fn set_ac_auto_boot(&mut self, enabled: bool) -> Result<()> {
        sysfs_write(&format!("{PLATFORM}/ac_auto_boot/ac_auto_boot"), if enabled { "1" } else { "0" })
    }

    fn battery_cycles(&mut self) -> Result<u16> {
        self.ec_window()?
            .battery_cycles()
            .ok_or_else(|| Error::Io(Diagnostic::new("err.no_battery_cycles", "EC did not report a battery cycle count", vec![])))
    }

    fn charge_voltage(&mut self) -> Result<ChargeVoltage> {
        self.ec_window()?.charge_voltage().ok_or_else(|| {
            Error::Io(Diagnostic::new("err.bad_voltage", "EC reported an implausible charge voltage", vec![]))
        })
    }

    fn set_fan_max(&mut self, enabled: bool) -> Result<()> {
        // W_UW_MODE overwrites all of 0x0751. Preserve the current mode bits.
        let raw = self.perf_mode_raw()?;
        let next = if enabled { raw | FAN_MAX_BIT } else { raw & !FAN_MAX_BIT };
        self.write(W_UW_MODE, next as i32)
    }
}

// Firmware emulator

/// Emulate a WUJIE 15X with the patched driver.
pub struct Mock {
    mode_raw: u8,
    charge: ChargeProfile,
    fn_lock: bool,
    /// Factory behavior allows writes to 0x07B9 without enforcing the limit.
    limit: ChargeLimit,
    kbd: KbdBacklight,
    usb_powershare: bool,
    ac_auto_boot: bool,
    tick: u32,
}

impl Default for Mock {
    fn default() -> Self {
        // tuxedo_io selects Balanced when loaded.
        Mock {
            mode_raw: 0x00,
            charge: ChargeProfile::HighCapacity,
            fn_lock: false,
            limit: ChargeLimit { percent: 100, active: false },
            // tuxedo_keyboard turns off the backlight when loaded.
            kbd: KbdBacklight { brightness: 0, max_brightness: 4, color: Some([255, 255, 255]) },
            usb_powershare: false,
            ac_auto_boot: false,
            tick: 0,
        }
    }
}

impl Backend for Mock {
    fn describe(&self) -> String {
        "mock (WUJIE 15X emulation)".into()
    }

    fn perf_mode_raw(&mut self) -> Result<u8> {
        Ok(self.mode_raw)
    }

    fn set_perf_mode(&mut self, mode: PerfMode) -> Result<()> {
        self.mode_raw = (self.mode_raw & !crate::protocol::PERF_MODE_MASK) | mode.ec_bits();
        Ok(())
    }

    fn charge_profile(&mut self) -> Result<ChargeProfile> {
        Ok(self.charge)
    }

    fn set_charge_profile(&mut self, profile: ChargeProfile) -> Result<()> {
        self.charge = profile;
        Ok(())
    }

    fn fn_lock(&mut self) -> Result<bool> {
        Ok(self.fn_lock)
    }

    fn set_fn_lock(&mut self, enabled: bool) -> Result<()> {
        self.fn_lock = enabled;
        Ok(())
    }

    fn fan_raw(&mut self, fan: u8) -> Result<u8> {
        self.tick = self.tick.wrapping_add(1);
        if self.mode_raw & FAN_MAX_BIT != 0 {
            return Ok(200);
        }
        let base = match PerfMode::from_raw(self.mode_raw) {
            Some(PerfMode::Office) => 40,
            Some(PerfMode::Turbo) => 140,
            _ => 80,
        };
        Ok(base + (self.tick % 10) as u8 + fan * 5)
    }

    fn ec_cpu_temp(&mut self) -> Result<u8> {
        Ok(48)
    }

    fn charge_limit(&mut self) -> Result<ChargeLimit> {
        Ok(self.limit)
    }

    fn set_charge_limit(&mut self, percent: u8) -> Result<()> {
        if !(1..=100).contains(&percent) {
            return Err(Error::Io(Diagnostic::plain("ioctl: Invalid argument")));
        }
        self.limit.percent = percent;
        Ok(())
    }

    fn unlock_charge_limit(&mut self) -> Result<()> {
        self.limit.active = true;
        Ok(())
    }

    fn fan_max(&mut self) -> Result<bool> {
        Ok(self.mode_raw & FAN_MAX_BIT != 0)
    }

    fn set_fan_max(&mut self, enabled: bool) -> Result<()> {
        self.mode_raw = if enabled { self.mode_raw | FAN_MAX_BIT } else { self.mode_raw & !FAN_MAX_BIT };
        Ok(())
    }

    fn kbd_backlight(&mut self) -> Result<KbdBacklight> {
        Ok(self.kbd)
    }

    fn set_kbd_brightness(&mut self, brightness: u8) -> Result<()> {
        if brightness > self.kbd.max_brightness {
            return Err(Error::Io(Diagnostic::plain("brightness: Invalid argument")));
        }
        self.kbd.brightness = brightness;
        Ok(())
    }

    fn set_kbd_color(&mut self, color: [u8; 3]) -> Result<()> {
        self.kbd.color = Some(color);
        Ok(())
    }

    fn usb_powershare(&mut self) -> Result<bool> {
        Ok(self.usb_powershare)
    }

    fn set_usb_powershare(&mut self, enabled: bool) -> Result<()> {
        self.usb_powershare = enabled;
        Ok(())
    }

    fn ac_auto_boot(&mut self) -> Result<bool> {
        Ok(self.ac_auto_boot)
    }

    fn battery_cycles(&mut self) -> Result<u16> {
        Ok(121)
    }

    fn charge_voltage(&mut self) -> Result<ChargeVoltage> {
        // The WUJIE 15X firmware bug applies the maximum reduction of 250 mV per cell.
        Ok(ChargeVoltage { charge_mv: 16800, full_mv: 17800, cells: 4 })
    }

    fn set_ac_auto_boot(&mut self, enabled: bool) -> Result<()> {
        self.ac_auto_boot = enabled;
        Ok(())
    }
}

/// Set the mode and verify EC readback.
pub fn apply_perf_mode(b: &mut dyn Backend, mode: PerfMode) -> Result<()> {
    b.set_perf_mode(mode)?;
    let raw = b.perf_mode_raw()?;
    if PerfMode::from_raw(raw) != Some(mode) {
        return Err(Error::NotApplied(Diagnostic::new(
            "err.mode_not_applied",
            format!("could not activate mode '{}', EC reports 0x{raw:02x}", mode.name()),
            vec![mode.name().into(), format!("{raw:02x}")],
        )));
    }
    Ok(())
}

pub fn apply_charge_profile(b: &mut dyn Backend, profile: ChargeProfile) -> Result<()> {
    b.set_charge_profile(profile)?;
    let now = b.charge_profile()?;
    if now != profile {
        return Err(Error::NotApplied(Diagnostic::new(
            "err.profile_not_applied",
            format!("could not activate charge profile '{}', current profile is '{}'", profile.name(), now.name()),
            vec![profile.name().into(), now.name().into()],
        )));
    }
    Ok(())
}

/// Apply the workaround only when necessary. A limit of 100 disables enforcement.
pub fn apply_charge_limit(b: &mut dyn Backend, percent: u8) -> Result<()> {
    if !(CHARGE_LIMIT_MIN..=CHARGE_LIMIT_MAX).contains(&percent) {
        return Err(Error::Io(Diagnostic::new(
            "err.limit_range",
            format!("invalid charge limit {percent}%, expected {CHARGE_LIMIT_MIN} to {CHARGE_LIMIT_MAX}"),
            vec![percent.to_string(), CHARGE_LIMIT_MIN.to_string(), CHARGE_LIMIT_MAX.to_string()],
        )));
    }
    b.set_charge_limit(percent)?;
    if percent < CHARGE_LIMIT_MAX && !b.charge_limit()?.active {
        b.unlock_charge_limit()?;
    }
    let now = b.charge_limit()?;
    if now.percent != percent {
        return Err(Error::NotApplied(Diagnostic::new(
            "err.limit_not_written",
            format!("failed to set charge limit to {percent}%, EC reports {}%", now.percent),
            vec![percent.to_string(), now.percent.to_string()],
        )));
    }
    if percent < CHARGE_LIMIT_MAX && !now.active {
        return Err(Error::NotApplied(Diagnostic::new(
            "err.limit_not_enabled",
            format!("charge limit set to {percent}% but not enabled by the EC (0x0742 bit 2 = 0)"),
            vec![percent.to_string()],
        )));
    }
    Ok(())
}

pub fn apply_fan_max(b: &mut dyn Backend, enabled: bool) -> Result<()> {
    b.set_fan_max(enabled)?;
    if b.fan_max()? != enabled {
        return Err(Error::NotApplied(Diagnostic::new(
            if enabled { "err.fan_not_enabled" } else { "err.fan_not_disabled" },
            format!("EC failed to {} maximum fan speed", if enabled { "enable" } else { "disable" }),
            vec![],
        )));
    }
    Ok(())
}

/// Convert the EC fan scale (0–200) to a percentage.
pub fn fan_percent(raw: u8) -> u8 {
    ((raw as u32 * 100 + 100) / 200).min(100) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_numbers_match_python_probe() {
        // Cross-checked with Python calls on the laptop (docs/HARDWARE.md).
        assert_eq!(R_UW_MODE, 0x8008_ef14);
        assert_eq!(W_UW_PERF_PROF, 0x4008_f018);
        // _IOR(0xef, 0x40, int32_t*), _IO(0xf0, 0x41).
        assert_eq!(R_UW_CHARGE_LIMIT, 0x8008_ef40);
        assert_eq!(W_UW_CHARGE_LIMIT_UNLOCK, 0x0000_f041);
        assert_eq!(W_UW_MODE, 0x4008_f012);
    }

    #[test]
    fn fan_max_keeps_mode() {
        let mut m = Mock::default();
        apply_perf_mode(&mut m, PerfMode::Turbo).unwrap();
        apply_fan_max(&mut m, true).unwrap();
        // Mode and fan changes must preserve each other's bits.
        apply_perf_mode(&mut m, PerfMode::Office).unwrap();
        assert!(m.fan_max().unwrap());
        apply_fan_max(&mut m, false).unwrap();
        assert_eq!(PerfMode::from_raw(m.perf_mode_raw().unwrap()), Some(PerfMode::Office));
    }

    #[test]
    fn charge_limit_unlocks_once() {
        let mut m = Mock::default();
        apply_charge_limit(&mut m, 80).unwrap();
        assert_eq!(m.charge_limit().unwrap(), ChargeLimit { percent: 80, active: true });
        apply_charge_limit(&mut m, 100).unwrap();
        assert!(!m.charge_limit().unwrap().effective());
        assert!(apply_charge_limit(&mut m, 10).is_err());
    }

    #[test]
    fn mock_round_trip() {
        let mut m = Mock::default();
        for mode in PerfMode::ALL {
            apply_perf_mode(&mut m, mode).unwrap();
        }
        apply_charge_profile(&mut m, ChargeProfile::Stationary).unwrap();
        assert_eq!(m.charge_profile().unwrap(), ChargeProfile::Stationary);
    }

    #[test]
    fn fan_percent_range() {
        assert_eq!(fan_percent(0), 0);
        assert_eq!(fan_percent(100), 50);
        assert_eq!(fan_percent(200), 100);
        assert_eq!(fan_percent(255), 100);
    }
}
