//! Read-only EC memory window (H2RAM).
//!
//! The first 4 KiB of EC memory are mapped at physical address 0xFED50000 (ECMG in DSDT, INOU0000 in
//! /proc/iomem). Windows ControlCenter reads this window too. It supplies cycle counts and charge targets
//! missing from tuxedo_io. PROT_READ prevents writes. See the EC 2.12 firmware analysis in
//! docs/RESEARCH.md.

use std::fs::OpenOptions;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

use crate::protocol::ChargeVoltage;

const BASE: libc::off_t = 0xFED5_0000;
const SIZE: usize = 0x1000;

/// Battery charge voltage in mV, big-endian.
const FULL_VOLTAGE: usize = 0x030E;
/// EC target after wear adjustment in mV, little-endian.
const CHARGE_VOLTAGE: usize = 0x0522;
/// Bits 7:6 encode the cell count.
const CELLS: usize = 0x0491;
/// Battery controller cycle count, little-endian.
const CYCLES: usize = 0x04A6;
/// Design capacity in mAh, little-endian. Used to validate the mapping.
const DESIGN_CAPACITY: usize = 0x0402;

pub struct EcWindow {
    ptr: *const u8,
}

// SAFETY: The mapping is read-only and uses volatile byte reads.
unsafe impl Send for EcWindow {}

impl EcWindow {
    pub fn open() -> Result<Self, String> {
        let f = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_SYNC)
            .open("/dev/mem")
            .map_err(|e| format!("/dev/mem: {e}"))?;
        // SAFETY: New mapping with page-aligned length and offset.
        let ptr = unsafe {
            libc::mmap(std::ptr::null_mut(), SIZE, libc::PROT_READ, libc::MAP_SHARED, f.as_raw_fd(), BASE)
        };
        if ptr == libc::MAP_FAILED {
            return Err(format!("EC window {BASE:#x}: {}", std::io::Error::last_os_error()));
        }
        let w = EcWindow { ptr: ptr as *const u8 };
        // Closed or unrelated windows read as 0xFF.
        let design = w.le(DESIGN_CAPACITY);
        if design == 0 || design == 0xFFFF {
            return Err(format!("EC window {BASE:#x} does not match MECHREVO (design capacity {design:#x})"));
        }
        Ok(w)
    }

    fn byte(&self, addr: usize) -> u8 {
        assert!(addr < SIZE);
        // SAFETY: Address is within the mapping. MMIO requires volatile reads.
        unsafe { self.ptr.add(addr).read_volatile() }
    }

    fn le(&self, addr: usize) -> u16 {
        u16::from(self.byte(addr)) | u16::from(self.byte(addr + 1)) << 8
    }

    fn be(&self, addr: usize) -> u16 {
        u16::from(self.byte(addr)) << 8 | u16::from(self.byte(addr + 1))
    }

    pub fn battery_cycles(&self) -> Option<u16> {
        Some(self.le(CYCLES)).filter(|&c| c < 10_000)
    }

    /// Return None for implausible readings (missing battery or different firmware).
    pub fn charge_voltage(&self) -> Option<ChargeVoltage> {
        let cells = match self.byte(CELLS) >> 6 {
            0b11 => 4,
            0b10 => 3,
            _ => return None,
        };
        let full_mv = self.be(FULL_VOLTAGE);
        let charge_mv = self.le(CHARGE_VOLTAGE);
        // Accept 3–4.6 V per cell and a target no higher than the base.
        let per_cell = |mv: u16| (3000..=4600).contains(&(u32::from(mv) / cells));
        (per_cell(full_mv) && per_cell(charge_mv) && charge_mv <= full_mv)
            .then_some(ChargeVoltage { charge_mv, full_mv, cells: cells as u8 })
    }
}

impl Drop for EcWindow {
    fn drop(&mut self) {
        // SAFETY: Release the exact mapping created in open().
        unsafe { libc::munmap(self.ptr as *mut libc::c_void, SIZE) };
    }
}
