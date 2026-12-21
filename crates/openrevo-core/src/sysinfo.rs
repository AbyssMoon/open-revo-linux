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

    // У той же платы с BIOS N.1.20MRO17 проверено только переключение без нагрузки.
    fn has_pro_measurements(&self) -> bool {
        self.vendor == "MECHREVO"
            && self.board == "WUJIE Series-X5SP4NAG"
            && self.bios_version == "N.1.10MRO07"
            && self.ec_version == "1.3"
    }

    /// Замеры stress-ng от USB-C PD 100 Вт (docs/HARDWARE.md).
    pub fn mode_limits(&self, mode: PerfMode) -> Option<ModeLimits> {
        if !self.is_wujie15x() && !self.has_pro_measurements() {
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
        if !self.has_pro_measurements() {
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

    #[test]
    fn power_measurements_match_tested_firmware() {
        let pro = SysInfo {
            vendor: "MECHREVO".into(),
            board: "WUJIE Series-X5SP4NAG".into(),
            bios_version: "N.1.10MRO07".into(),
            ec_version: "1.3".into(),
            ..SysInfo::default()
        };
        let base = SysInfo { board: BOARD_WUJIE15X.into(), ..SysInfo::default() };
        for info in [&pro, &base] {
            assert_eq!(info.mode_limits(PerfMode::Office), Some((25, 30)));
            assert_eq!(info.mode_limits(PerfMode::Balanced), Some((45, 50)));
            assert_eq!(info.mode_limits(PerfMode::Turbo), Some((65, 70)));
        }

        assert_eq!(pro.battery_mode_limits(PerfMode::Office), Some((25, 30)));
        assert_eq!(pro.battery_mode_limits(PerfMode::Balanced), Some((35, 40)));
        assert_eq!(pro.battery_mode_limits(PerfMode::Turbo), Some((54, 60)));
        for mode in PerfMode::ALL {
            assert_eq!(base.battery_mode_limits(mode), None);
        }

        for other in [
            SysInfo { bios_version: "N.1.20MRO17".into(), ..pro.clone() },
            SysInfo { ec_version: "1.20".into(), ..pro.clone() },
            SysInfo { ec_version: String::new(), ..pro.clone() },
            SysInfo { board: "WUJIE Series-X5SP4NAGX".into(), ..pro.clone() },
            SysInfo { vendor: "OTHER".into(), ..pro },
        ] {
            for mode in PerfMode::ALL {
                assert_eq!(other.mode_limits(mode), None);
                assert_eq!(other.battery_mode_limits(mode), None);
            }
        }
    }
}
