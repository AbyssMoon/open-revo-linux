//! Linux support for MECHREVO laptops on Uniwill / TongFang using patched tuxedo-drivers.

pub mod acpi_events;
pub mod backend;
pub mod diagnostic;
pub mod ec_window;
pub mod ipc;
pub mod power;
pub mod protocol;
pub mod sysinfo;
