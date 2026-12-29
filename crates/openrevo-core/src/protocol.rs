//! Firmware performance modes and charge profiles.
//!
//! tuxedo_io calls uw_set_performance_profile_v1 to clear 0xb0 in EC register 0x0751 and set 0xa0, 0x00
//! or 0x10. tuxedo_keyboard exposes bits 4–5 of 0x07A6 through charging_profile in sysfs. See
//! docs/HARDWARE.md.

use serde::{Deserialize, Serialize};

/// Mode mask in 0x0751. Preserve unrelated bits such as 0x40 for maximum fan speed.
pub const PERF_MODE_MASK: u8 = 0xb0;

/// With this bit set, both fans run at 200/200 regardless of temperature. Mode changes preserve it.
/// Loading tuxedo_io clears the entire register.
pub const FAN_MAX_BIT: u8 = 0x40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerfMode {
    /// ControlCenter Office mode, PL1 25 W on WUJIE 15X.
    Office,
    /// Balanced, 45 W.
    Balanced,
    /// Turbo, 65 W.
    Turbo,
}

impl PerfMode {
    pub const ALL: [PerfMode; 3] = [PerfMode::Office, PerfMode::Balanced, PerfMode::Turbo];

    /// W_UW_PERF_PROF argument (enum uw_perf_profiles_v1).
    pub fn ioctl_value(self) -> i32 {
        match self {
            PerfMode::Office => 1,
            PerfMode::Balanced => 2,
            PerfMode::Turbo => 3,
        }
    }

    /// Mode bits written to 0x0751 by tuxedo_io.
    pub fn ec_bits(self) -> u8 {
        match self {
            PerfMode::Office => 0xa0,
            PerfMode::Balanced => 0x00,
            PerfMode::Turbo => 0x10,
        }
    }

    /// Decode the raw 0x0751 value (R_UW_MODE).
    pub fn from_raw(raw: u8) -> Option<Self> {
        let bits = raw & PERF_MODE_MASK;
        Self::ALL.into_iter().find(|m| m.ec_bits() == bits)
    }

    pub fn name(self) -> &'static str {
        match self {
            PerfMode::Office => "office",
            PerfMode::Balanced => "balanced",
            PerfMode::Turbo => "turbo",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "office" | "quiet" | "silent" => Some(PerfMode::Office),
            "balanced" | "balance" => Some(PerfMode::Balanced),
            "turbo" | "performance" => Some(PerfMode::Turbo),
            _ => None,
        }
    }
}

/// Charge profiles exposed by tuxedo_keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargeProfile {
    /// Full charge.
    #[default]
    HighCapacity,
    Balanced,
    /// Mostly plugged in.
    Stationary,
}

impl ChargeProfile {
    pub const ALL: [ChargeProfile; 3] =
        [ChargeProfile::HighCapacity, ChargeProfile::Balanced, ChargeProfile::Stationary];

    /// Value of charging_profile in sysfs.
    pub fn name(self) -> &'static str {
        match self {
            ChargeProfile::HighCapacity => "high_capacity",
            ChargeProfile::Balanced => "balanced",
            ChargeProfile::Stationary => "stationary",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "high_capacity" | "full" | "off" => Some(ChargeProfile::HighCapacity),
            "balanced" => Some(ChargeProfile::Balanced),
            "stationary" => Some(ChargeProfile::Stationary),
            _ => None,
        }
    }

    /// When the driver supports a limit, the UI profile determines the percentage and the firmware
    /// profile stays at high_capacity.
    pub fn limit_percent(self) -> u8 {
        match self {
            ChargeProfile::HighCapacity => CHARGE_LIMIT_MAX,
            ChargeProfile::Balanced => 80,
            ChargeProfile::Stationary => 60,
        }
    }

    /// Map a limit to a profile. None indicates a custom limit.
    pub fn from_limit(percent: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.limit_percent() == percent)
    }
}

/// Charge limit in 0x07B9. 100 disables the limit.
pub const CHARGE_LIMIT_MIN: u8 = 40;
pub const CHARGE_LIMIT_MAX: u8 = 100;

/// The EC enforces the limit only when bit 2 of 0x0742 is set. Writing 0x07B9 alone may require the
/// workaround in patch 0003.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeLimit {
    pub percent: u8,
    pub active: bool,
}

impl ChargeLimit {
    /// Whether the EC enforces this limit.
    pub fn effective(self) -> bool {
        self.active && self.percent < CHARGE_LIMIT_MAX
    }

    /// Effective charging target. Use 100 for inactive or unset limits (factory value 0).
    pub fn effective_percent(self) -> u8 {
        if self.effective() && self.percent > 0 {
            self.percent
        } else {
            CHARGE_LIMIT_MAX
        }
    }
}

/// EC charge target. Firmware reduces it by 50–250 mV per cell based on wear (docs/RESEARCH.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeVoltage {
    /// EC target in mV.
    pub charge_mv: u16,
    /// Full voltage requested by the battery in mV.
    pub full_mv: u16,
    pub cells: u8,
}

impl ChargeVoltage {
    /// Reduction per cell in mV.
    pub fn derating_per_cell(self) -> u16 {
        (self.full_mv - self.charge_mv) / u16::from(self.cells.max(1))
    }
}

/// Keyboard backlight (/sys/class/leds/*:kbd_backlight).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbdBacklight {
    /// Zero means off.
    pub brightness: u8,
    pub max_brightness: u8,
    /// RGB color or None for single-color devices.
    pub color: Option<[u8; 3]>,
}

/// Preset backlight colors by name and RGB value.
pub const KBD_COLORS: [(&str, [u8; 3]); 8] = [
    ("white", [255, 255, 255]),
    ("red", [255, 0, 0]),
    ("orange", [255, 96, 0]),
    ("yellow", [255, 200, 0]),
    ("green", [0, 255, 0]),
    ("cyan", [0, 255, 255]),
    ("blue", [0, 0, 255]),
    ("purple", [160, 0, 255]),
];

/// Parse a name from [`KBD_COLORS`], RRGGBB or #RRGGBB.
pub fn parse_kbd_color(s: &str) -> Option<[u8; 3]> {
    if let Some((_, c)) = KBD_COLORS.iter().find(|(n, _)| *n == s) {
        return Some(*c);
    }
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let ch = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([ch(0)?, ch(2)?, ch(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perf_mode_from_ec() {
        assert_eq!(PerfMode::from_raw(0x00), Some(PerfMode::Balanced));
        assert_eq!(PerfMode::from_raw(0xa0), Some(PerfMode::Office));
        assert_eq!(PerfMode::from_raw(0x10), Some(PerfMode::Turbo));
        // Maximum fan speed must not change the mode.
        assert_eq!(PerfMode::from_raw(0x50), Some(PerfMode::Turbo));
        // tuxedo_io never sets 0x80 without 0x20.
        assert_eq!(PerfMode::from_raw(0x80), None);
    }

    #[test]
    fn names_round_trip() {
        for m in PerfMode::ALL {
            assert_eq!(PerfMode::from_name(m.name()), Some(m));
        }
        for p in ChargeProfile::ALL {
            assert_eq!(ChargeProfile::from_name(p.name()), Some(p));
            assert_eq!(ChargeProfile::from_limit(p.limit_percent()), Some(p));
        }
    }

    #[test]
    fn charge_voltage_derating() {
        let v = ChargeVoltage { charge_mv: 16800, full_mv: 17800, cells: 4 };
        assert_eq!(v.derating_per_cell(), 250);
    }

    #[test]
    fn kbd_colors() {
        assert_eq!(parse_kbd_color("red"), Some([255, 0, 0]));
        assert_eq!(parse_kbd_color("#00ff80"), Some([0, 255, 128]));
        assert_eq!(parse_kbd_color("00FF80"), Some([0, 255, 128]));
        assert_eq!(parse_kbd_color("12345"), None);
        assert_eq!(parse_kbd_color("гг0000"), None);
    }

    #[test]
    fn effective_limit() {
        // Factory default is 0x07B9 = 0 with no enforcement.
        assert_eq!(ChargeLimit { percent: 0, active: false }.effective_percent(), 100);
        assert_eq!(ChargeLimit { percent: 60, active: false }.effective_percent(), 100);
        assert_eq!(ChargeLimit { percent: 60, active: true }.effective_percent(), 60);
        assert_eq!(ChargeProfile::from_limit(70), None);
    }
}
