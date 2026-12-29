//! openrevod runs as root.
//!
//! * Handle mode, profile and charge limit requests over a Unix socket.
//!   Restore settings after boot and resume since loading tuxedo_io selects Balanced.
//! * Detect changes made by hotkeys or firmware and
//!   remember the new mode.
//! * Measure CPU power via the root-only RAPL counter.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use openrevo_core::backend::{self, fan_percent, Backend, Mock, TuxedoIo};
use openrevo_core::diagnostic::Diagnostic;
use openrevo_core::ipc::{Request, Response, Status, DEFAULT_SOCKET};
use openrevo_core::power::EnergyCounter;
use openrevo_core::protocol::{self, ChargeProfile, PerfMode};
use openrevo_core::sysinfo::SysInfo;
use serde::{Deserialize, Serialize};

const DEFAULT_STATE: &str = "/var/lib/openrevo/state.json";
const WATCH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    perf_mode: Option<PerfMode>,
    /// Firmware charging_profile. On boards with percentage limits, keep it at high_capacity and map UI
    /// profiles to limits.
    #[serde(default)]
    charge_profile: Option<ChargeProfile>,
    /// Only apply explicit user choices. Leave factory defaults alone.
    #[serde(default)]
    charge_limit: Option<u8>,
    /// tuxedo_keyboard disables the backlight on load. Also remember changes made with Fn keys.
    #[serde(default)]
    kbd_brightness: Option<u8>,
    #[serde(default)]
    kbd_color: Option<[u8; 3]>,
    #[serde(default)]
    usb_powershare: Option<bool>,
    #[serde(default)]
    ac_auto_boot: Option<bool>,
}

struct Daemon {
    backend: Box<dyn Backend>,
    profiles_available: i32,
    /// Charge limits require patch 0003 and a listed board.
    has_limit: bool,
    /// Resume restores the fan override. Restarting the daemon or rebooting resets it to automatic.
    fan_max: bool,
    saved: Saved,
    state_path: PathBuf,
    sysinfo: SysInfo,
    cpu_power_w: Option<f64>,
    /// Last observed EC mode distinguishes hotkey events from our writes.
    last_mode: Option<PerfMode>,
    /// Track keyboard brightness for the same reason.
    last_kbd: Option<u8>,
}

impl Daemon {
    fn save(&self) {
        if let Some(dir) = self.state_path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let json = serde_json::to_string_pretty(&self.saved).expect("serialize");
        if let Err(e) = fs::write(&self.state_path, json) {
            log(&format!("failed to save {}: {e}", self.state_path.display()));
        }
    }

    fn current_mode(&mut self) -> Option<PerfMode> {
        self.backend.perf_mode_raw().ok().and_then(PerfMode::from_raw)
    }

    /// Restore saved mode, profile and charge limit if different from firmware.
    fn reapply(&mut self, reason: &str) {
        if let Some(mode) = self.saved.perf_mode {
            if self.current_mode() != Some(mode) {
                match backend::apply_perf_mode(self.backend.as_mut(), mode) {
                    Ok(()) => log(&format!("restored mode '{}' ({reason})", mode.name())),
                    Err(e) => log(&format!("failed to restore mode '{}' ({reason}): {e}", mode.name())),
                }
            }
        }
        if let Some(p) = self.saved.charge_profile {
            if self.backend.charge_profile().ok() != Some(p) {
                match backend::apply_charge_profile(self.backend.as_mut(), p) {
                    Ok(()) => log(&format!("restored charge profile '{}' ({reason})", p.name())),
                    Err(e) => log(&format!("failed to restore charge profile '{}' ({reason}): {e}", p.name())),
                }
            }
        }
        if let Some(p) = self.saved.charge_limit.filter(|_| self.has_limit) {
            let ok = self.backend.charge_limit().is_ok_and(|l| {
                l.percent == p && (l.active || p >= protocol::CHARGE_LIMIT_MAX)
            });
            if !ok {
                match backend::apply_charge_limit(self.backend.as_mut(), p) {
                    Ok(()) => log(&format!("restored charge limit of {p}% ({reason})")),
                    Err(e) => log(&format!("failed to restore charge limit of {p}% ({reason}): {e}")),
                }
            }
        }
        let kbd = self.backend.kbd_backlight().ok();
        if let (Some(c), Some(k)) = (self.saved.kbd_color, kbd) {
            if k.color.is_some_and(|now| now != c) {
                if let Err(e) = self.backend.set_kbd_color(c) {
                    log(&format!("failed to restore backlight color ({reason}): {e}"));
                }
            }
        }
        if let (Some(b), Some(k)) = (self.saved.kbd_brightness, kbd) {
            if k.brightness != b {
                match self.backend.set_kbd_brightness(b) {
                    Ok(()) => log(&format!("restored backlight brightness {b}/{} ({reason})", k.max_brightness)),
                    Err(e) => log(&format!("failed to restore backlight ({reason}): {e}")),
                }
            }
        }
        self.last_kbd = self.backend.kbd_backlight().ok().map(|k| k.brightness);
        if let Some(v) = self.saved.usb_powershare {
            if self.backend.usb_powershare().ok() == Some(!v) {
                if let Err(e) = self.backend.set_usb_powershare(v) {
                    log(&format!("failed to restore USB power while off ({reason}): {e}"));
                }
            }
        }
        if let Some(v) = self.saved.ac_auto_boot {
            if self.backend.ac_auto_boot().ok() == Some(!v) {
                if let Err(e) = self.backend.set_ac_auto_boot(v) {
                    log(&format!("failed to restore power on AC connect ({reason}): {e}"));
                }
            }
        }
        if self.fan_max && self.backend.fan_max().ok() == Some(false) {
            match backend::apply_fan_max(self.backend.as_mut(), true) {
                Ok(()) => log(&format!("restored maximum fan speed ({reason})")),
                Err(e) => log(&format!("failed to restore maximum fan speed ({reason}): {e}")),
            }
        }
        self.last_mode = self.current_mode();
    }

    /// Keep the firmware profile at high_capacity when limiting charge. Other profiles reduce reported
    /// full capacity and would apply a second reduction.
    fn set_charge_limit(&mut self, percent: u8) -> backend::Result<()> {
        // Check support before changing the profile so even limit off preserves stationary.
        if !self.has_limit {
            return Err(backend::Error::Unsupported(Diagnostic::new(
                "err.limit_unsupported",
                "this model does not support percentage limits. Use openrevo charge to select a profile",
                vec![],
            )));
        }
        if self.backend.charge_profile().ok() != Some(ChargeProfile::HighCapacity) {
            backend::apply_charge_profile(self.backend.as_mut(), ChargeProfile::HighCapacity)?;
        }
        self.saved.charge_profile = Some(ChargeProfile::HighCapacity);
        backend::apply_charge_limit(self.backend.as_mut(), percent)?;
        self.saved.charge_limit = Some(percent);
        self.save();
        Ok(())
    }

    /// Migrate older profile-only settings to a limit. Return true when the new state needs applying.
    fn migrate_charge_profile(&mut self) -> bool {
        if !self.has_limit || self.saved.charge_limit.is_some() {
            return false;
        }
        match self.saved.charge_profile {
            Some(p) if p != ChargeProfile::HighCapacity => {
                log(&format!("charge profile '{}' now uses a {}% limit", p.name(), p.limit_percent()));
                self.saved.charge_profile = Some(ChargeProfile::HighCapacity);
                self.saved.charge_limit = Some(p.limit_percent());
                self.save();
                true
            }
            _ => false,
        }
    }

    fn status(&mut self) -> Status {
        fn ok<T>(errors: &mut Vec<Diagnostic>, r: backend::Result<T>, context: &str, what: &str) -> Option<T> {
            r.map_err(|e| {
                let mut d = e.into_diagnostic();
                d.message = format!("{what}: {d}");
                d.context = Some(context.into());
                errors.push(d);
            })
            .ok()
        }
        let mut errors = Vec::new();
        let perf_mode_raw = ok(&mut errors, self.backend.perf_mode_raw(), "err.prefix.perf", "mode");
        let fw_profile =
            ok(&mut errors, self.backend.charge_profile(), "err.prefix.charge_profile", "charge profile");
        let (charge_profile, charge_limit) = if self.has_limit {
            let limit = ok(&mut errors, self.backend.charge_limit(), "err.prefix.charge_limit", "charge limit");
            (limit.and_then(|l| ChargeProfile::from_limit(l.effective_percent())), limit)
        } else {
            (fw_profile, None)
        };
        let fan_max = self.backend.fan_max().ok();
        // Optional feature. Suppress errors on unsupported models.
        let kbd_backlight = self.backend.kbd_backlight().ok();
        let usb_powershare = self.backend.usb_powershare().ok();
        let ac_auto_boot = self.backend.ac_auto_boot().ok();
        let battery_cycles = self.backend.battery_cycles().ok();
        let charge_voltage = self.backend.charge_voltage().ok();
        // Optional feature. Suppress errors on unsupported models.
        let fn_lock = self.backend.fn_lock().ok();
        let fan1_pct = self.backend.fan_raw(0).ok().map(fan_percent);
        let fan2_pct = self.backend.fan_raw(1).ok().map(fan_percent);
        let ec_cpu_temp = self.backend.ec_cpu_temp().ok().filter(|&t| t > 0);
        if self.profiles_available < 3 {
            errors.push(Diagnostic::new(
                "err.no_modes_board",
                format!(
                    "driver did not enable modes for board '{}', mode switching unavailable",
                    self.sysinfo.board
                ),
                vec![self.sysinfo.board.clone()],
            ));
        }
        Status {
            backend: self.backend.describe(),
            perf_mode_raw,
            perf_mode_saved: self.saved.perf_mode,
            profiles_available: self.profiles_available,
            charge_profile,
            charge_limit,
            fn_lock,
            fan1_pct,
            fan2_pct,
            fan_max,
            kbd_backlight,
            usb_powershare,
            ac_auto_boot,
            battery_cycles,
            charge_voltage,
            ec_cpu_temp,
            cpu_power_w: self.cpu_power_w,
            errors,
            sysinfo: self.sysinfo.clone(),
        }
    }

    fn handle(&mut self, req: Request) -> Response {
        let result = match req {
            Request::Status => Ok(()),
            Request::SetPerfMode { mode } => backend::apply_perf_mode(self.backend.as_mut(), mode).map(|()| {
                log(&format!("mode '{}'", mode.name()));
                self.last_mode = Some(mode);
                self.saved.perf_mode = Some(mode);
                self.save();
            }),
            Request::SetChargeProfile { profile } if self.has_limit => {
                let percent = profile.limit_percent();
                self.set_charge_limit(percent)
                    .map(|()| log(&format!("charge profile '{}', limit {percent}%", profile.name())))
            }
            Request::SetChargeProfile { profile } => {
                backend::apply_charge_profile(self.backend.as_mut(), profile).map(|()| {
                    log(&format!("charge profile '{}'", profile.name()));
                    self.saved.charge_profile = Some(profile);
                    self.save();
                })
            }
            Request::SetChargeLimit { percent } => {
                self.set_charge_limit(percent).map(|()| log(&format!("charge limit {percent}%")))
            }
            Request::SetFnLock { enabled } => self.backend.set_fn_lock(enabled),
            Request::SetFanMax { enabled } => backend::apply_fan_max(self.backend.as_mut(), enabled).map(|()| {
                log(&format!("maximum fan speed: {}", if enabled { "on" } else { "off" }));
                self.fan_max = enabled;
            }),
            Request::SetKbdBrightness { brightness } => {
                self.backend.set_kbd_brightness(brightness).map(|()| {
                    self.last_kbd = Some(brightness);
                    self.saved.kbd_brightness = Some(brightness);
                    self.save();
                })
            }
            Request::SetKbdColor { color } => self.backend.set_kbd_color(color).map(|()| {
                self.saved.kbd_color = Some(color);
                self.save();
            }),
            Request::SetUsbPowershare { enabled } => self.backend.set_usb_powershare(enabled).map(|()| {
                log(&format!("USB power while off: {}", if enabled { "on" } else { "off" }));
                self.saved.usb_powershare = Some(enabled);
                self.save();
            }),
            Request::SetAcAutoBoot { enabled } => self.backend.set_ac_auto_boot(enabled).map(|()| {
                log(&format!("power on AC connect: {}", if enabled { "on" } else { "off" }));
                self.saved.ac_auto_boot = Some(enabled);
                self.save();
            }),
            Request::Reapply => {
                self.reapply("user request");
                Ok(())
            }
        };
        match result {
            Ok(()) => Response::Ok { status: self.status() },
            Err(e) => {
                log(&format!("error: {e}"));
                Response::Error { diagnostic: e.into_diagnostic() }
            }
        }
    }
}

fn log(msg: &str) {
    // systemd forwards stderr to journald.
    eprintln!("{msg}");
}

fn usage() -> ! {
    eprintln!(
        "Usage: openrevod [--mock] [--socket PATH] [--state PATH]\n\
         \n  --mock     emulate firmware for development without hardware\n\
         \x20 --socket   socket path (default {DEFAULT_SOCKET})\n\
         \x20 --state    settings file (default {DEFAULT_STATE})"
    );
    std::process::exit(2)
}

/// Wait for uniwill_wmi initialization. For about one second tuxedo_io reports a missing Uniwill
/// interface.
const DRIVER_WAIT: Duration = Duration::from_secs(15);

fn open_driver() -> backend::Result<TuxedoIo> {
    let start = Instant::now();
    loop {
        match TuxedoIo::open() {
            Ok(b) => return Ok(b),
            Err(e) if start.elapsed() >= DRIVER_WAIT => return Err(e),
            Err(_) => thread::sleep(Duration::from_millis(500)),
        }
    }
}

/// Time since boot including suspend, which Instant excludes.
fn boottime() -> Option<f64> {
    fs::read_to_string("/proc/uptime")
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Track suspend, external mode changes and CPU power.
fn watcher(daemon: Arc<Mutex<Daemon>>) {
    let start = Instant::now();
    let base = boottime().unwrap_or(0.0);
    let mut slept = 0.0;
    let counter = EnergyCounter::open();
    let mut energy = counter.as_ref().and_then(EnergyCounter::read);
    loop {
        thread::sleep(WATCH_INTERVAL);

        let now_energy = counter.as_ref().and_then(EnergyCounter::read);
        let cpu_power = match (&counter, energy, now_energy) {
            (Some(c), Some(a), Some(b)) => c.average_w(a, b),
            _ => None,
        };
        energy = now_energy;

        let mut resumed = false;
        if let Some(now) = boottime() {
            let total_sleep = (now - base) - start.elapsed().as_secs_f64();
            resumed = total_sleep - slept > 1.0;
            slept = total_sleep;
        }

        let mut d = daemon.lock().unwrap();
        d.cpu_power_w = cpu_power;
        if resumed {
            d.reapply("resume");
            continue;
        }
        let last = d.last_mode;
        if let Some(m) = d.current_mode().filter(|&m| Some(m) != last) {
            log(&format!("mode changed outside the daemon to '{}'", m.name()));
            d.last_mode = Some(m);
            d.saved.perf_mode = Some(m);
            d.save();
        }
        // Restore Fn-key brightness changes after reboot too.
        let last_kbd = d.last_kbd;
        if let Some(b) = d.backend.kbd_backlight().ok().map(|k| k.brightness).filter(|&b| Some(b) != last_kbd) {
            d.last_kbd = Some(b);
            if last_kbd.is_some() {
                d.saved.kbd_brightness = Some(b);
                d.save();
            }
        }
    }
}

fn serve(stream: UnixStream, daemon: Arc<Mutex<Daemon>>) {
    let Ok(mut writer) = stream.try_clone() else { return };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let resp = match serde_json::from_str::<Request>(&line) {
            Ok(req) => daemon.lock().unwrap().handle(req),
            Err(e) => Response::Error {
                diagnostic: Diagnostic::new("err.bad_request", format!("invalid request: {e}"), vec![e.to_string()]),
            },
        };
        let mut out = serde_json::to_string(&resp).expect("serialize");
        out.push('\n');
        if writer.write_all(out.as_bytes()).is_err() {
            break;
        }
    }
}

fn main() {
    let mut mock = false;
    let mut socket = DEFAULT_SOCKET.to_string();
    let mut state = DEFAULT_STATE.to_string();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--mock" => mock = true,
            "--socket" => socket = args.next().unwrap_or_else(|| usage()),
            "--state" => state = args.next().unwrap_or_else(|| usage()),
            _ => usage(),
        }
    }

    let (mut backend, profiles_available): (Box<dyn Backend>, i32) = if mock {
        (Box::new(Mock::default()), 3)
    } else {
        let b = open_driver().unwrap_or_else(|e| {
            log(&e.to_string());
            std::process::exit(1);
        });
        let n = b.profiles_available();
        (Box::new(b), n)
    };

    let state_path = PathBuf::from(state);
    let saved: Option<Saved> = fs::read_to_string(&state_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let first_run = saved.is_none();

    let has_limit = !matches!(backend.charge_limit(), Err(backend::Error::Unsupported(_)));
    let mut daemon = Daemon {
        backend,
        profiles_available,
        has_limit,
        fan_max: false,
        saved: saved.unwrap_or_default(),
        state_path,
        sysinfo: SysInfo::read(),
        cpu_power_w: None,
        last_mode: None,
        last_kbd: None,
    };
    log(&format!("backend: {}", daemon.backend.describe()));
    if !mock && !daemon.sysinfo.is_mechrevo() {
        log(&format!(
            "warning: vendor '{}', model not on the list of supported MECHREVO laptops",
            daemon.sysinfo.vendor
        ));
    }

    if first_run {
        // On first launch, adopt the current settings.
        daemon.saved.perf_mode = daemon.current_mode();
        daemon.saved.charge_profile = daemon.backend.charge_profile().ok();
        daemon.save();
        daemon.last_mode = daemon.current_mode();
        log("first run, imported firmware settings");
    }
    if daemon.migrate_charge_profile() || !first_run {
        daemon.reapply("startup");
    }

    let daemon = Arc::new(Mutex::new(daemon));
    {
        let d = daemon.clone();
        thread::spawn(move || watcher(d));
    }

    let _ = fs::remove_file(&socket);
    if let Some(dir) = Path::new(&socket).parent() {
        let _ = fs::create_dir_all(dir);
    }
    let listener = UnixListener::bind(&socket).unwrap_or_else(|e| {
        log(&format!("failed to open socket {socket}: {e}"));
        std::process::exit(1);
    });
    // Unprivileged clients can issue only the supported commands.
    let _ = fs::set_permissions(&socket, fs::Permissions::from_mode(0o666));
    log(&format!("listening on {socket}"));

    for stream in listener.incoming().flatten() {
        let d = daemon.clone();
        thread::spawn(move || serve(stream, d));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn daemon(has_limit: bool) -> Daemon {
        Daemon {
            backend: Box::new(Mock::default()),
            profiles_available: 3,
            has_limit,
            fan_max: false,
            saved: Saved::default(),
            state_path: PathBuf::from("/dev/null"),
            sysinfo: SysInfo::default(),
            cpu_power_w: None,
            last_mode: None,
            last_kbd: None,
        }
    }

    #[test]
    fn diagnostic_codes_survive_ipc() {
        let mut d = daemon(true);
        let reply = d.handle(Request::SetChargeLimit { percent: 5 });
        let json = serde_json::to_string(&reply).unwrap();
        let Response::Error { diagnostic } = serde_json::from_str(&json).unwrap() else {
            panic!("expected charge limit error");
        };
        assert_eq!(diagnostic.code, "err.limit_range");
        assert_eq!(diagnostic.args, ["5", "40", "100"]);
        assert!(diagnostic.message.contains("5%"));

        d.profiles_available = 0;
        d.sysinfo.board = "Test Board".into();
        let status = d.status();
        assert_eq!(status.errors[0].code, "err.no_modes_board");
        assert_eq!(status.errors[0].args, ["Test Board"]);
    }

    #[test]
    fn firmware_profiles_survive_unsupported_limit_and_reapply() {
        let mut d = daemon(false);
        for profile in ChargeProfile::ALL {
            let Response::Ok { status } = d.handle(Request::SetChargeProfile { profile }) else {
                panic!("cannot select {profile:?}");
            };
            assert_eq!(status.charge_profile, Some(profile));
            assert!(status.charge_limit.is_none());
            assert!(d.saved.charge_limit.is_none());
            for percent in [70, 100] {
                assert!(matches!(d.handle(Request::SetChargeLimit { percent }), Response::Error { .. }));
                assert_eq!(d.backend.charge_profile().unwrap(), profile);
                assert_eq!(d.saved.charge_profile, Some(profile));
            }
        }
        // Settings migrated from a board with percentage limits.
        d.saved.charge_limit = Some(60);
        d.backend.set_charge_profile(ChargeProfile::HighCapacity).unwrap();
        d.reapply("test");
        assert_eq!(d.backend.charge_profile().unwrap(), ChargeProfile::Stationary);
        assert_eq!(d.backend.charge_limit().unwrap().percent, 100);
    }

    #[test]
    fn supported_limits_still_use_high_capacity() {
        let mut d = daemon(true);
        for profile in ChargeProfile::ALL {
            let Response::Ok { status } = d.handle(Request::SetChargeProfile { profile }) else {
                panic!("cannot select {profile:?}");
            };
            assert_eq!(status.charge_profile, Some(profile));
            assert_eq!(status.charge_limit.unwrap().percent, profile.limit_percent());
            assert_eq!(d.backend.charge_profile().unwrap(), ChargeProfile::HighCapacity);
        }
    }
}
