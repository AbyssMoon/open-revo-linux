//! Сведения о системе из DMI.

use std::fs;

use serde::{Deserialize, Serialize};

use crate::protocol::PerfMode;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SysInfo {
    pub vendor: String,
    pub product: String,
    pub board: String,
    pub sku: String,
    pub bios_version: String,
    pub bios_date: String,
    pub ec_version: String,
    /// Читается только от root, поэтому заполняется демоном.
    pub serial: String,
}

/// Измеренная мощность CPU в режиме: (длительная, кратковременная), Вт.
pub type ModeLimits = (u32, u32);

fn dmi(name: &str) -> String {
    fs::read_to_string(format!("/sys/class/dmi/id/{name}"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Плата MECHREVO WUJIE 15X (Ryzen 7 8845HS) — та же платформа, что TUXEDO
/// InfinityBook Pro Gen9 AMD (`GXxHRXx`).
pub const BOARD_WUJIE15X: &str = "WUJIE15-GX5HRXG";

impl SysInfo {
    pub fn read() -> Self {
        Self {
            vendor: dmi("sys_vendor"),
            product: dmi("product_name"),
            board: dmi("board_name"),
            sku: dmi("product_sku"),
            bios_version: dmi("bios_version"),
            bios_date: dmi("bios_date"),
            ec_version: dmi("ec_firmware_release"),
            serial: dmi("product_serial"),
        }
    }

    pub fn is_mechrevo(&self) -> bool {
        self.vendor.to_lowercase().contains("mechrevo")
    }

    pub fn is_wujie15x(&self) -> bool {
        self.board == BOARD_WUJIE15X
    }

    pub fn is_wujie15x_pro(&self) -> bool {
        self.vendor == "MECHREVO" && self.board == "WUJIE Series-X5SP4NAG"
    }

    /// Замеры stress-ng от USB-C PD 100 Вт (docs/HARDWARE.md).
    pub fn mode_limits(&self, mode: PerfMode) -> Option<ModeLimits> {
        if !self.is_wujie15x() && !self.is_wujie15x_pro() {
            return None;
        }
        Some(match mode {
            PerfMode::Office => (25, 30),
            PerfMode::Balanced => (45, 50),
            PerfMode::Turbo => (65, 70),
        })
    }

    /// От батареи прошивка может менять мощность при тех же битах режима.
    pub fn battery_mode_limits(&self, mode: PerfMode) -> Option<ModeLimits> {
        if !self.is_wujie15x_pro() {
            return None;
        }
        Some(match mode {
            PerfMode::Office => (25, 30),
            PerfMode::Balanced => (35, 40),
            PerfMode::Turbo => (54, 60),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(name: &str) -> SysInfo {
        SysInfo { vendor: "MECHREVO".into(), board: name.into(), ..SysInfo::default() }
    }

    #[test]
    fn wujie_modes_do_not_depend_on_firmware_versions() {
        for (bios, ec) in [
            ("N.1.10MRO07", "1.3"),
            ("N.1.20MRO17", "1.20"),
            ("N.1.14MRO50", "2.12"),
            ("unknown", "9.99"),
            ("", ""),
        ] {
            for name in [BOARD_WUJIE15X, "WUJIE Series-X5SP4NAG"] {
                let info = SysInfo {
                    bios_version: bios.into(),
                    ec_version: ec.into(),
                    ..board(name)
                };
                assert_eq!(info.mode_limits(PerfMode::Office), Some((25, 30)));
                assert_eq!(info.mode_limits(PerfMode::Balanced), Some((45, 50)));
                assert_eq!(info.mode_limits(PerfMode::Turbo), Some((65, 70)));
                if name == BOARD_WUJIE15X {
                    for mode in PerfMode::ALL {
                        assert_eq!(info.battery_mode_limits(mode), None);
                    }
                } else {
                    assert_eq!(info.battery_mode_limits(PerfMode::Office), Some((25, 30)));
                    assert_eq!(info.battery_mode_limits(PerfMode::Balanced), Some((35, 40)));
                    assert_eq!(info.battery_mode_limits(PerfMode::Turbo), Some((54, 60)));
                }
            }
        }
    }

    #[test]
    fn unrelated_boards_have_no_wujie_measurements() {
        for other in [
            board("WUJIE15-GX5HRXGX"),
            board("WUJIE Series-X5SP4NAGX"),
            board("KUANGSHI-JIGUANG Series-X6xx57TW"),
            SysInfo { vendor: "OTHER".into(), ..board("WUJIE Series-X5SP4NAG") },
        ] {
            for mode in PerfMode::ALL {
                assert_eq!(other.mode_limits(mode), None);
                assert_eq!(other.battery_mode_limits(mode), None);
            }
        }
    }
}
