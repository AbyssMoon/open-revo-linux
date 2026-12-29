//! Command-line client and driver probe.

use openrevo_core::backend::{fan_percent, Backend, Mock, TuxedoIo};
use openrevo_core::ipc::{self, Request, Status};
use openrevo_core::protocol::{
    parse_kbd_color, ChargeLimit, ChargeProfile, ChargeVoltage, PerfMode, CHARGE_LIMIT_MAX, CHARGE_LIMIT_MIN, KBD_COLORS,
};
use openrevo_core::sysinfo::SysInfo;

const USAGE: &str = "\
Usage: openrevo COMMAND

Commands using openrevod
  status                                  Show current settings and telemetry
  perf office|balanced|turbo              Set performance mode
  charge high_capacity|balanced|stationary
                                          Select charging profile (100/80/60% only on WUJIE15-GX5HRXG)
  limit 40..100|off                       Set charge limit on WUJIE15-GX5HRXG (off = 100%)
  fanmax on|off|toggle                    Run fans at maximum speed
  fnlock on|off|toggle                    Fn Lock
  kbd off|on|toggle|0..N                  Set keyboard backlight (N = maximum brightness)
  kbd color NAME|RRGGBB                   Choose white, red, orange, yellow, green,
                                          cyan, blue, purple or a custom RGB color
  usbcharge on|off                        Power USB ports while the laptop is off
  acboot on|off                           Power on when AC is connected
  reapply                                 Reapply saved settings

Direct access to /dev/tuxedo_io (read-only, requires root, no daemon needed)
  probe [--mock]                          Check the driver and read registers

Set OPENREVO_SOCKET to override the daemon socket path.";

fn die(msg: impl std::fmt::Display) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(1)
}

fn onoff(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "on",
        Some(false) => "off",
        None => "—",
    }
}

fn mode_line(raw: Option<u8>) -> String {
    match raw {
        Some(v) => match PerfMode::from_raw(v) {
            Some(m) => format!("{} (EC 0x{v:02x})", m.name()),
            None => format!("unknown (EC 0x{v:02x})"),
        },
        None => "—".into(),
    }
}

fn limit_line(l: ChargeLimit) -> String {
    if l.effective() {
        format!("{}%", l.percent)
    } else if l.percent > 0 && l.percent < CHARGE_LIMIT_MAX {
        format!("off (EC stores {}% but does not enforce it)", l.percent)
    } else {
        "off".into()
    }
}

fn voltage_line(v: ChargeVoltage) -> String {
    let d = v.derating_per_cell();
    let note = if d > 0 { format!(", EC reduces voltage by {d} mV per cell") } else { String::new() };
    format!("{:.2} of {:.2} V ({}S{note})", f64::from(v.charge_mv) / 1000.0, f64::from(v.full_mv) / 1000.0, v.cells)
}

fn print_status(s: &Status) {
    let i = &s.sysinfo;
    println!("Backend:         {}", s.backend);
    println!("Device:          {} {} (board {})", i.vendor, i.product, i.board);
    println!("BIOS / EC:       {} ({}) / {}", i.bios_version, i.bios_date, i.ec_version);
    println!("Mode:            {}", mode_line(s.perf_mode_raw));
    if let Some(m) = s.perf_mode() {
        if let Some((pl1, pl2)) = i.mode_limits(m) {
            println!("                 measured on AC: {pl1} W sustained, {pl2} W short-term");
        }
        if let Some((pl1, pl2)) = i.battery_mode_limits(m) {
            println!("                 measured on battery: {pl1} W sustained, {pl2} W short-term");
        }
    }
    let charge = match (s.charge_profile, s.charge_limit) {
        (Some(p), _) => p.name(),
        (None, Some(_)) => "custom limit",
        (None, None) => "—",
    };
    println!("Charge profile:  {charge}");
    if let Some(l) = s.charge_limit {
        println!("Charge limit:    {}", limit_line(l));
    }
    println!("Fn Lock:         {}", onoff(s.fn_lock));
    if let Some(k) = s.kbd_backlight {
        let color = k.color.map_or(String::new(), |[r, g, b]| format!(", color #{r:02x}{g:02x}{b:02x}"));
        let level = if k.brightness == 0 { "off".to_string() } else { format!("{}/{}", k.brightness, k.max_brightness) };
        println!("Backlight:       {level}{color}");
    }
    if s.usb_powershare.is_some() {
        println!("USB when off:    {}", onoff(s.usb_powershare));
    }
    if s.ac_auto_boot.is_some() {
        println!("Boot on AC:      {}", onoff(s.ac_auto_boot));
    }
    if let Some(c) = s.battery_cycles {
        println!("Battery cycles:  {c}");
    }
    if let Some(v) = s.charge_voltage {
        println!("Charge voltage:  {}", voltage_line(v));
    }
    let pct = |v: Option<u8>| v.map_or("—".to_string(), |v| format!("{v}%"));
    let max = if s.fan_max == Some(true) { " (maximum)" } else { "" };
    println!("Fans:            {} / {}{max}", pct(s.fan1_pct), pct(s.fan2_pct));
    if let Some(t) = s.ec_cpu_temp {
        println!("EC temperature:  {t} °C");
    }
    if let Some(p) = s.cpu_power_w {
        println!("CPU power:       {p:.1} W");
    }
    for e in &s.errors {
        println!("! {e}");
    }
}

fn probe(mock: bool) {
    let i = SysInfo::read();
    println!("DMI: {} {} / board {} / BIOS {} ({}) / EC {}", i.vendor, i.product, i.board, i.bios_version, i.bios_date, i.ec_version);
    let (mut b, profiles): (Box<dyn Backend>, i32) = if mock {
        (Box::new(Mock::default()), 3)
    } else {
        match TuxedoIo::open() {
            Ok(b) => {
                let n = b.profiles_available();
                (Box::new(b), n)
            }
            Err(e) => die(e),
        }
    };
    println!("Backend: {}", b.describe());
    println!("Driver modes: {profiles}{}", if profiles < 3 { " — board not listed in the driver, mode switching unavailable" } else { "" });
    match b.perf_mode_raw() {
        Ok(v) => println!("0x0751 (mode): {}", mode_line(Some(v))),
        Err(e) => println!("0x0751 (mode): error: {e}"),
    }
    match b.charge_profile() {
        Ok(p) => println!("Charge profile: {}", p.name()),
        Err(e) => println!("Charge profile: {e}"),
    }
    match b.charge_limit() {
        Ok(l) => println!(
            "Charge limit: 0x07B9 = {}%, 0x0742 bit 2 = {} — {}",
            l.percent,
            l.active as u8,
            limit_line(l)
        ),
        Err(e) => println!("Charge limit: {e}"),
    }
    match b.battery_cycles() {
        Ok(c) => println!("Battery cycles: {c}"),
        Err(e) => println!("Battery cycles: {e}"),
    }
    match b.charge_voltage() {
        Ok(v) => println!("Charge voltage: {}", voltage_line(v)),
        Err(e) => println!("Charge voltage: {e}"),
    }
    match b.fn_lock() {
        Ok(v) => println!("fn_lock: {}", onoff(Some(v))),
        Err(e) => println!("fn_lock: {e}"),
    }
    for fan in 0..2 {
        match b.fan_raw(fan) {
            Ok(v) => println!("Fan {}: {v}/200 ({}%)", fan + 1, fan_percent(v)),
            Err(e) => println!("Fan {}: {e}", fan + 1),
        }
    }
    match b.ec_cpu_temp() {
        Ok(v) => println!("CPU temperature from EC: {v} °C"),
        Err(e) => println!("CPU temperature from EC: {e}"),
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("{USAGE}");
        return;
    }
    let mock = match args.iter().position(|a| a == "--mock") {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    };
    let cmd = args.remove(0);
    let arg = |i: usize| args.get(i).map(String::as_str);

    let req = match cmd.as_str() {
        "status" => Request::Status,
        "perf" => {
            let s = arg(0).unwrap_or_else(|| die(USAGE));
            Request::SetPerfMode {
                mode: PerfMode::from_name(s).unwrap_or_else(|| die(format!("unknown mode: {s}"))),
            }
        }
        "charge" => {
            let s = arg(0).unwrap_or_else(|| die(USAGE));
            Request::SetChargeProfile {
                profile: ChargeProfile::from_name(s).unwrap_or_else(|| die(format!("unknown profile: {s}"))),
            }
        }
        "limit" => {
            let s = arg(0).unwrap_or_else(|| die(USAGE));
            let percent = match s {
                "off" | "none" => CHARGE_LIMIT_MAX,
                _ => s
                    .trim_end_matches('%')
                    .parse()
                    .ok()
                    .filter(|p| (CHARGE_LIMIT_MIN..=CHARGE_LIMIT_MAX).contains(p))
                    .unwrap_or_else(|| die(format!("charge limit must be {CHARGE_LIMIT_MIN} to {CHARGE_LIMIT_MAX} or off"))),
            };
            Request::SetChargeLimit { percent }
        }
        "fnlock" => Request::SetFnLock {
            enabled: match arg(0) {
                Some("on") => true,
                Some("off") => false,
                Some("toggle") => match ipc::request(&Request::Status) {
                    Ok(s) => !s.fn_lock.unwrap_or_else(|| die("Fn Lock is not supported")),
                    Err(e) => die(e),
                },
                _ => die(USAGE),
            },
        },
        "fanmax" => Request::SetFanMax {
            enabled: match arg(0) {
                Some("on") => true,
                Some("off") => false,
                Some("toggle") => match ipc::request(&Request::Status) {
                    Ok(s) => !s.fan_max.unwrap_or_else(|| die("cannot reach the EC")),
                    Err(e) => die(e),
                },
                _ => die(USAGE),
            },
        },
        "kbd" => {
            let status = || ipc::request(&Request::Status).unwrap_or_else(|e| die(e));
            let kbd = || status().kbd_backlight.unwrap_or_else(|| die("keyboard backlight not found"));
            match arg(0) {
                Some("color") => {
                    let s = arg(1).unwrap_or_else(|| die(USAGE));
                    let color = parse_kbd_color(s).unwrap_or_else(|| {
                        let names: Vec<&str> = KBD_COLORS.iter().map(|(n, _)| *n).collect();
                        die(format!("expected a color name ({}) or RRGGBB", names.join(", ")))
                    });
                    Request::SetKbdColor { color }
                }
                Some("off") => Request::SetKbdBrightness { brightness: 0 },
                // Turn on at half brightness.
                Some("on") => Request::SetKbdBrightness { brightness: kbd().max_brightness.div_ceil(2) },
                Some("toggle") => {
                    let k = kbd();
                    let brightness = if k.brightness > 0 { 0 } else { k.max_brightness.div_ceil(2) };
                    Request::SetKbdBrightness { brightness }
                }
                Some(n) => {
                    let max = kbd().max_brightness;
                    let brightness = n
                        .parse()
                        .ok()
                        .filter(|b| *b <= max)
                        .unwrap_or_else(|| die(format!("expected brightness from 0 to {max}, off, on or toggle")));
                    Request::SetKbdBrightness { brightness }
                }
                None => die(USAGE),
            }
        }
        "usbcharge" | "acboot" => {
            let enabled = match arg(0) {
                Some("on") => true,
                Some("off") => false,
                _ => die(USAGE),
            };
            if cmd == "usbcharge" {
                Request::SetUsbPowershare { enabled }
            } else {
                Request::SetAcAutoBoot { enabled }
            }
        }
        "reapply" => Request::Reapply,
        "probe" => {
            probe(mock);
            return;
        }
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            return;
        }
        other => die(format!("unknown command: {other}\n\n{USAGE}")),
    };

    match ipc::request(&req) {
        Ok(status) => print_status(&status),
        Err(e) => die(e),
    }
}
