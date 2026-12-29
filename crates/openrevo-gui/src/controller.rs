//! Controller bridges QML and openrevod.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use openrevo_core::acpi_events;
use openrevo_core::diagnostic::Diagnostic;
use openrevo_core::ipc::{self, IpcError, Request, Status};
use openrevo_core::protocol::{parse_kbd_color, ChargeProfile, PerfMode};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, connected)]
        #[qproperty(QString, error_text)]
        /// Last command error while the daemon was reachable.
        #[qproperty(QString, action_error)]
        #[qproperty(QString, backend)]
        /// Mode name (office, balanced or turbo), empty if unknown.
        #[qproperty(QString, perf_mode)]
        #[qproperty(i32, perf_raw)]
        /// The driver reports 3 modes on listed boards and 0 otherwise.
        #[qproperty(i32, profiles_available)]
        /// high_capacity, balanced, stationary or empty.
        #[qproperty(QString, charge_profile)]
        /// Charge limit in percent (-1 unsupported, 100 unrestricted).
        #[qproperty(i32, charge_limit)]
        /// The EC enforces the limit (bit 2 of 0x0742).
        #[qproperty(bool, charge_limit_active)]
        /// -1 unsupported, 0 off, 1 on.
        #[qproperty(i32, fn_lock)]
        /// Fan speeds in percent (-1 unknown).
        #[qproperty(i32, fan1)]
        #[qproperty(i32, fan2)]
        /// Fan override (-1 unknown, 0 automatic, 1 maximum).
        #[qproperty(i32, fan_max)]
        /// Keyboard brightness (-1 unavailable, 0 off).
        #[qproperty(i32, kbd_brightness)]
        #[qproperty(i32, kbd_max)]
        /// Backlight color as #rrggbb, empty for single-color keyboards.
        #[qproperty(QString, kbd_color)]
        /// -1 unsupported, 0 off, 1 on.
        #[qproperty(i32, usb_powershare)]
        #[qproperty(i32, ac_auto_boot)]
        /// Battery cycles (-1 unknown).
        #[qproperty(i32, battery_cycles)]
        /// EC target and battery-requested voltage in mV (-1 unknown).
        #[qproperty(i32, charge_voltage_mv)]
        #[qproperty(i32, full_voltage_mv)]
        /// Voltage reduction per cell in mV.
        #[qproperty(i32, voltage_derating)]
        /// CPU package power in watts (-1 unknown).
        #[qproperty(f64, cpu_power)]
        /// Mean core frequency in MHz and Tctl temperature in °C (-1 unknown).
        #[qproperty(i32, cpu_freq)]
        #[qproperty(i32, cpu_temp)]
        #[qproperty(i32, battery_capacity)]
        /// Battery power in watts (positive charging, negative discharging, zero idle).
        #[qproperty(f64, battery_power)]
        /// Current, full and design capacity in Wh (-1 unknown).
        #[qproperty(f64, battery_energy)]
        #[qproperty(f64, battery_energy_full)]
        #[qproperty(f64, battery_energy_design)]
        /// Charging / Discharging / Not charging / Full.
        #[qproperty(QString, battery_status)]
        /// -1 unknown, 0 battery, 1 AC.
        #[qproperty(i32, ac_online)]
        /// Saved UI preference (auto, en, ru or zh) and resolved system language.
        #[qproperty(QString, language)]
        #[qproperty(QString, system_language)]
        #[qproperty(bool, settings_failed)]
        #[qproperty(QString, sys_vendor)]
        #[qproperty(QString, sys_product)]
        #[qproperty(QString, sys_board)]
        #[qproperty(QString, sys_bios_version)]
        #[qproperty(QString, sys_bios_date)]
        #[qproperty(QString, sys_ec_version)]
        #[qproperty(QString, sys_serial)]
        #[qproperty(bool, is_mechrevo)]
        /// JSON mapping modes to measured sustained and short-term power, or {}.
        #[qproperty(QString, mode_limits)]
        type Controller = super::ControllerRust;

        #[qinvokable]
        fn refresh(self: Pin<&mut Controller>);

        #[qinvokable]
        fn set_perf(self: Pin<&mut Controller>, mode: &QString);

        #[qinvokable]
        fn set_charge(self: Pin<&mut Controller>, profile: &QString);

        #[qinvokable]
        fn request_fan_max(self: Pin<&mut Controller>, enabled: bool);

        #[qinvokable]
        fn request_kbd_brightness(self: Pin<&mut Controller>, brightness: i32);

        /// `#rrggbb`.
        #[qinvokable]
        fn request_kbd_color(self: Pin<&mut Controller>, color: &QString);

        #[qinvokable]
        fn request_usb_powershare(self: Pin<&mut Controller>, enabled: bool);

        #[qinvokable]
        fn request_ac_auto_boot(self: Pin<&mut Controller>, enabled: bool);

        #[qinvokable]
        fn request_fn_lock(self: Pin<&mut Controller>, enabled: bool);

        /// Apply and save the interface language.
        #[qinvokable]
        fn change_language(self: Pin<&mut Controller>, language: &QString);

        /// Start handling requests from subsequent launches.
        #[qinvokable]
        fn listen_instances(self: Pin<&mut Controller>);

        /// Refresh on ACPI events such as AC changes and hotkeys.
        #[qinvokable]
        fn listen_events(self: Pin<&mut Controller>);

        /// Another instance requested that the window be shown.
        #[qsignal]
        fn show_requested(self: Pin<&mut Controller>);
    }

    impl cxx_qt::Threading for Controller {}
}

pub struct ControllerRust {
    connected: bool,
    error_text: QString,
    action_error: QString,
    backend: QString,
    perf_mode: QString,
    perf_raw: i32,
    profiles_available: i32,
    charge_profile: QString,
    charge_limit: i32,
    charge_limit_active: bool,
    fn_lock: i32,
    fan1: i32,
    fan2: i32,
    fan_max: i32,
    kbd_brightness: i32,
    kbd_max: i32,
    kbd_color: QString,
    usb_powershare: i32,
    ac_auto_boot: i32,
    battery_cycles: i32,
    charge_voltage_mv: i32,
    full_voltage_mv: i32,
    voltage_derating: i32,
    cpu_power: f64,
    cpu_freq: i32,
    cpu_temp: i32,
    battery_capacity: i32,
    battery_power: f64,
    battery_energy: f64,
    battery_energy_full: f64,
    battery_energy_design: f64,
    battery_status: QString,
    ac_online: i32,
    language: QString,
    system_language: QString,
    settings_failed: bool,
    sys_vendor: QString,
    sys_product: QString,
    sys_board: QString,
    sys_bios_version: QString,
    sys_bios_date: QString,
    sys_ec_version: QString,
    sys_serial: QString,
    is_mechrevo: bool,
    mode_limits: QString,
}

impl Default for ControllerRust {
    fn default() -> Self {
        Self {
            connected: false,
            error_text: QString::default(),
            action_error: QString::default(),
            backend: QString::default(),
            perf_mode: QString::default(),
            perf_raw: -1,
            profiles_available: 0,
            charge_profile: QString::default(),
            charge_limit: -1,
            charge_limit_active: false,
            fn_lock: -1,
            fan1: -1,
            fan2: -1,
            fan_max: -1,
            kbd_brightness: -1,
            kbd_max: 0,
            kbd_color: QString::default(),
            usb_powershare: -1,
            ac_auto_boot: -1,
            battery_cycles: -1,
            charge_voltage_mv: -1,
            full_voltage_mv: -1,
            voltage_derating: 0,
            cpu_power: -1.0,
            cpu_freq: -1,
            cpu_temp: -1,
            battery_capacity: -1,
            battery_power: 0.0,
            battery_energy: -1.0,
            battery_energy_full: -1.0,
            battery_energy_design: -1.0,
            battery_status: QString::default(),
            ac_online: -1,
            language: QString::from(load_language()),
            system_language: QString::from(system_language()),
            settings_failed: false,
            sys_vendor: QString::default(),
            sys_product: QString::default(),
            sys_board: QString::default(),
            sys_bios_version: QString::default(),
            sys_bios_date: QString::default(),
            sys_ec_version: QString::default(),
            sys_serial: QString::default(),
            is_mechrevo: false,
            mode_limits: QString::from("{}"),
        }
    }
}

/// Map POSIX locale names and language tags to supported UI languages.
fn locale_language(locale: &str) -> &'static str {
    match locale.split(['_', '-', '.', '@']).next().unwrap_or("").to_ascii_lowercase().as_str() {
        "ru" => "ru",
        "zh" => "zh",
        _ => "en",
    }
}

// Use the message locale rather than the date or number format. Keep the
// resolved value separate so "auto" follows locale changes on the next launch.
fn system_language() -> &'static str {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    if !matches!(locale.as_str(), "C" | "POSIX") {
        if let Ok(preferred) = std::env::var("LANGUAGE") {
            if let Some(first) = preferred.split(':').find(|code| !code.is_empty()) {
                return locale_language(first);
            }
        }
    }
    locale_language(&locale)
}

fn normalize_language(code: Option<&str>) -> &'static str {
    match code {
        Some("en") => "en",
        Some("zh") => "zh",
        Some("ru") => "ru",
        _ => "auto",
    }
}

/// User settings in $XDG_CONFIG_HOME/openrevo/gui.json.
fn settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("openrevo").join("gui.json"))
}

fn read_settings(path: &std::path::Path) -> io::Result<serde_json::Value> {
    match fs::read(path) {
        Ok(data) => serde_json::from_slice(&data).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(serde_json::json!({})),
        Err(e) => Err(e),
    }
}

fn load_language() -> &'static str {
    let settings = settings_path().and_then(|path| read_settings(&path).ok());
    normalize_language(settings.as_ref().and_then(|v| v.get("language")?.as_str()))
}

// Preserve corrupt files for recovery. Replace valid settings only after a successful write.
fn save_language(path: &std::path::Path, language: &str) -> io::Result<()> {
    let mut settings = read_settings(path)?;
    let obj = settings
        .as_object_mut()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "gui.json: expected a JSON object"))?;
    obj.insert("language".into(), serde_json::json!(language));
    let parent = path.parent().ok_or_else(|| io::Error::other("missing configuration directory"))?;
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(".gui-{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp)?;
    let result = (|| {
        serde_json::to_writer_pretty(&mut file, &settings)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn diagnostics_json(items: &[Diagnostic]) -> QString {
    if items.is_empty() {
        return QString::default();
    }
    QString::from(serde_json::to_string(items).unwrap().as_str())
}

#[derive(Default)]
struct PowerSupply {
    capacity: Option<i32>,
    status: Option<String>,
    ac: Option<bool>,
    /// Watts, positive while charging and negative while discharging.
    power: Option<f64>,
    energy: Option<f64>,
    energy_full: Option<f64>,
    energy_design: Option<f64>,
}

/// Read battery and AC status from /sys/class/power_supply without root. If only charge in µAh is
/// available, estimate energy using design voltage.
fn power_supply() -> PowerSupply {
    let mut ps = PowerSupply::default();
    let read = |p: std::path::PathBuf| fs::read_to_string(p).ok().map(|s| s.trim().to_string());
    let num = |p: std::path::PathBuf| read(p).and_then(|v| v.parse::<f64>().ok());
    for e in fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten() {
        let dir = e.path();
        match read(dir.join("type")).as_deref() {
            Some("Battery") if ps.capacity.is_none() => {
                ps.capacity = read(dir.join("capacity")).and_then(|v| v.parse().ok());
                ps.status = read(dir.join("status"));
                let watts = num(dir.join("power_now")).map(|v| v / 1e6).or_else(|| {
                    Some(num(dir.join("current_now"))? * num(dir.join("voltage_now"))? / 1e12)
                });
                let sign = match ps.status.as_deref() {
                    Some("Discharging") => -1.0,
                    Some("Charging") => 1.0,
                    _ => 0.0,
                };
                ps.power = watts.map(|w| w.abs() * sign);
                let volts = num(dir.join("voltage_min_design")).map(|v| v / 1e6);
                let wh = |energy: &str, charge: &str| {
                    num(dir.join(energy))
                        .map(|v| v / 1e6)
                        .or_else(|| Some(num(dir.join(charge))? / 1e6 * volts?))
                };
                ps.energy = wh("energy_now", "charge_now");
                ps.energy_full = wh("energy_full", "charge_full");
                ps.energy_design = wh("energy_full_design", "charge_full_design");
            }
            Some("Mains") => {
                let online = read(dir.join("online")).as_deref() == Some("1");
                ps.ac = Some(ps.ac.unwrap_or(false) || online);
            }
            _ => {}
        }
    }
    ps
}

/// Current average frequency across cores in MHz.
fn cpu_freq_mhz() -> Option<i32> {
    let (mut sum, mut n) = (0u64, 0u64);
    for e in fs::read_dir("/sys/devices/system/cpu").ok()?.flatten() {
        let p = e.path().join("cpufreq/scaling_cur_freq");
        if let Some(v) = fs::read_to_string(p).ok().and_then(|s| s.trim().parse::<u64>().ok()) {
            sum += v;
            n += 1;
        }
    }
    (n > 0).then(|| (sum / n / 1000) as i32)
}

/// CPU temperature from k10temp (Tctl) in °C.
fn cpu_temp_c() -> Option<i32> {
    for e in fs::read_dir("/sys/class/hwmon").ok()?.flatten() {
        let dir = e.path();
        if fs::read_to_string(dir.join("name")).ok()?.trim() == "k10temp" {
            let v: i32 = fs::read_to_string(dir.join("temp1_input")).ok()?.trim().parse().ok()?;
            return Some(v / 1000);
        }
    }
    None
}

impl qobject::Controller {
    fn update_power(mut self: Pin<&mut Self>) {
        self.as_mut().set_cpu_freq(cpu_freq_mhz().unwrap_or(-1));
        self.as_mut().set_cpu_temp(cpu_temp_c().unwrap_or(-1));
        let ps = power_supply();
        self.as_mut().set_battery_capacity(ps.capacity.unwrap_or(-1));
        self.as_mut()
            .set_battery_status(QString::from(ps.status.unwrap_or_default().as_str()));
        self.as_mut().set_ac_online(ps.ac.map_or(-1, i32::from));
        self.as_mut().set_battery_power(ps.power.unwrap_or(0.0));
        self.as_mut().set_battery_energy(ps.energy.unwrap_or(-1.0));
        self.as_mut()
            .set_battery_energy_full(ps.energy_full.unwrap_or(-1.0));
        self.as_mut()
            .set_battery_energy_design(ps.energy_design.unwrap_or(-1.0));
    }

    /// Show command errors separately and refresh state after failure.
    fn apply_action(mut self: Pin<&mut Self>, result: Result<Status, IpcError>) {
        match result {
            Err(IpcError::Daemon(e)) => {
                self.as_mut().set_action_error(diagnostics_json(&[e]));
                let status = ipc::request(&Request::Status);
                self.apply(status);
            }
            other => {
                self.as_mut().set_action_error(QString::default());
                self.apply(other);
            }
        }
    }

    fn apply(mut self: Pin<&mut Self>, result: Result<Status, IpcError>) {
        self.as_mut().update_power();
        let s = match result {
            Ok(s) => s,
            Err(IpcError::Connect(e) | IpcError::Daemon(e)) => {
                self.as_mut().set_connected(false);
                self.as_mut().set_error_text(diagnostics_json(&[e]));
                return;
            }
        };
        self.as_mut().set_connected(true);
        self.as_mut().set_error_text(diagnostics_json(&s.errors));
        self.as_mut().set_backend(QString::from(s.backend.as_str()));

        self.as_mut().set_perf_raw(s.perf_mode_raw.map_or(-1, i32::from));
        self.as_mut()
            .set_perf_mode(QString::from(s.perf_mode().map_or("", PerfMode::name)));
        self.as_mut().set_profiles_available(s.profiles_available);
        self.as_mut().set_charge_profile(QString::from(
            s.charge_profile.map_or("", ChargeProfile::name),
        ));
        self.as_mut()
            .set_charge_limit(s.charge_limit.map_or(-1, |l| i32::from(l.percent)));
        self.as_mut()
            .set_charge_limit_active(s.charge_limit.is_some_and(|l| l.active));
        self.as_mut().set_fn_lock(s.fn_lock.map_or(-1, i32::from));
        self.as_mut().set_fan1(s.fan1_pct.map_or(-1, i32::from));
        self.as_mut().set_fan2(s.fan2_pct.map_or(-1, i32::from));
        self.as_mut().set_fan_max(s.fan_max.map_or(-1, i32::from));
        self.as_mut()
            .set_kbd_brightness(s.kbd_backlight.map_or(-1, |k| i32::from(k.brightness)));
        self.as_mut()
            .set_kbd_max(s.kbd_backlight.map_or(0, |k| i32::from(k.max_brightness)));
        self.as_mut().set_kbd_color(QString::from(
            s.kbd_backlight
                .and_then(|k| k.color)
                .map_or(String::new(), |[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")),
        ));
        self.as_mut().set_usb_powershare(s.usb_powershare.map_or(-1, i32::from));
        self.as_mut().set_ac_auto_boot(s.ac_auto_boot.map_or(-1, i32::from));
        self.as_mut().set_battery_cycles(s.battery_cycles.map_or(-1, i32::from));
        let v = s.charge_voltage;
        self.as_mut().set_charge_voltage_mv(v.map_or(-1, |v| i32::from(v.charge_mv)));
        self.as_mut().set_full_voltage_mv(v.map_or(-1, |v| i32::from(v.full_mv)));
        self.as_mut().set_voltage_derating(v.map_or(0, |v| i32::from(v.derating_per_cell())));
        self.as_mut().set_cpu_power(s.cpu_power_w.unwrap_or(-1.0));
        // Fall back to the temperature used by the EC for fan control.
        if *self.cpu_temp() < 0 {
            let t = s.ec_cpu_temp.map_or(-1, i32::from);
            self.as_mut().set_cpu_temp(t);
        }

        let i = &s.sysinfo;
        self.as_mut().set_sys_vendor(QString::from(i.vendor.as_str()));
        self.as_mut().set_sys_product(QString::from(i.product.as_str()));
        self.as_mut().set_sys_board(QString::from(i.board.as_str()));
        self.as_mut()
            .set_sys_bios_version(QString::from(i.bios_version.as_str()));
        self.as_mut()
            .set_sys_bios_date(QString::from(i.bios_date.as_str()));
        self.as_mut()
            .set_sys_ec_version(QString::from(i.ec_version.as_str()));
        self.as_mut().set_sys_serial(QString::from(i.serial.as_str()));
        self.as_mut().set_is_mechrevo(i.is_mechrevo());
        let on_battery = *self.ac_online() == 0;
        let limits: serde_json::Map<String, serde_json::Value> = PerfMode::ALL
            .into_iter()
            .filter_map(|m| {
                let watts = if on_battery { i.battery_mode_limits(m) } else { i.mode_limits(m) }?;
                Some((m.name().to_string(), serde_json::json!(watts)))
            })
            .collect();
        let limits = serde_json::Value::Object(limits).to_string();
        self.as_mut().set_mode_limits(QString::from(limits.as_str()));
    }

    pub fn refresh(self: Pin<&mut Self>) {
        self.apply(ipc::request(&Request::Status));
    }

    pub fn set_perf(self: Pin<&mut Self>, mode: &QString) {
        let Some(mode) = PerfMode::from_name(&mode.to_string()) else {
            return;
        };
        self.apply_action(ipc::request(&Request::SetPerfMode { mode }));
    }

    pub fn set_charge(self: Pin<&mut Self>, profile: &QString) {
        let Some(profile) = ChargeProfile::from_name(&profile.to_string()) else {
            return;
        };
        self.apply_action(ipc::request(&Request::SetChargeProfile { profile }));
    }

    pub fn request_fan_max(self: Pin<&mut Self>, enabled: bool) {
        self.apply_action(ipc::request(&Request::SetFanMax { enabled }));
    }

    pub fn request_kbd_brightness(self: Pin<&mut Self>, brightness: i32) {
        let Ok(brightness) = u8::try_from(brightness) else {
            return;
        };
        self.apply_action(ipc::request(&Request::SetKbdBrightness { brightness }));
    }

    pub fn request_kbd_color(self: Pin<&mut Self>, color: &QString) {
        let Some(color) = parse_kbd_color(&color.to_string()) else {
            return;
        };
        self.apply_action(ipc::request(&Request::SetKbdColor { color }));
    }

    pub fn request_usb_powershare(self: Pin<&mut Self>, enabled: bool) {
        self.apply_action(ipc::request(&Request::SetUsbPowershare { enabled }));
    }

    pub fn request_ac_auto_boot(self: Pin<&mut Self>, enabled: bool) {
        self.apply_action(ipc::request(&Request::SetAcAutoBoot { enabled }));
    }

    pub fn request_fn_lock(self: Pin<&mut Self>, enabled: bool) {
        self.apply_action(ipc::request(&Request::SetFnLock { enabled }));
    }

    pub fn change_language(mut self: Pin<&mut Self>, language: &QString) {
        let code = language.to_string();
        let code = match code.as_str() {
            "auto" | "ru" | "en" | "zh" => code.as_str(),
            _ => return,
        };
        self.as_mut().set_language(QString::from(code));
        let result = settings_path()
            .ok_or_else(|| io::Error::other("configuration directory not set"))
            .and_then(|path| save_language(&path, code));
        self.as_mut().set_settings_failed(result.is_err());
        if let Err(e) = result {
            eprintln!("Could not save interface language: {e}");
        }
    }

    pub fn listen_instances(self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        crate::single_instance::listen(move || {
            let _ = thread.queue(|ctl| ctl.show_requested());
        });
    }

    pub fn listen_events(self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            // Keep polling on a timer if ACPI events are unavailable.
            let Ok(listener) = acpi_events::Listener::open() else { return };
            while let Ok(events) = listener.next() {
                let relevant = events
                    .iter()
                    .any(|e| e.device_class == "wmi" || e.device_class == "ac_adapter");
                if relevant && thread.queue(|ctl| ctl.refresh()).is_err() {
                    break;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{fs, normalize_language, read_settings, save_language};

    #[test]
    fn settings_preserve_other_keys_and_reject_corrupt_files() {
        let dir = std::env::temp_dir().join(format!("openrevo-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("openrevo/gui.json");
        save_language(&path, "en").unwrap();
        assert_eq!(read_settings(&path).unwrap()["language"], "en");

        fs::write(&path, r#"{"other":42}"#).unwrap();
        save_language(&path, "zh").unwrap();
        assert_eq!(read_settings(&path).unwrap(), serde_json::json!({"language":"zh","other":42}));

        save_language(&path, "auto").unwrap();
        assert_eq!(read_settings(&path).unwrap()["language"], "auto");
        for invalid in ["[]", "{"] {
            fs::write(&path, invalid).unwrap();
            assert!(save_language(&path, "ru").is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keeps_only_supported_languages() {
        assert_eq!(normalize_language(Some("ru")), "ru");
        assert_eq!(normalize_language(Some("en")), "en");
        assert_eq!(normalize_language(Some("zh")), "zh");
        assert_eq!(normalize_language(Some("de")), "auto");
        assert_eq!(normalize_language(None), "auto");
        assert_eq!(normalize_language(Some("auto")), "auto");
    }

    #[test]
    fn resolves_system_locale_and_defaults_to_english() {
        for (locale, expected) in [
            ("ru_RU.UTF-8", "ru"), ("ru", "ru"), ("zh_CN", "zh"), ("zh-Hans-CN", "zh"),
            ("en_US", "en"), ("de_DE.UTF-8", "en"), ("C", "en"), ("", "en"),
        ] {
            assert_eq!(super::locale_language(locale), expected, "{locale}");
        }
    }
}
