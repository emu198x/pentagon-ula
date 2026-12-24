//! Pentagon ULA — the simplest Spectrum-family ULA.
//!
//! Source references:
//! - `knowledge/chips/pentagon-ula.md`
//! - Adapted from `../Emu198x-Older/crates/pentagon-ula/src/lib.rs`
//!
//! The Pentagon was a Russian Spectrum clone (mass-produced 1991-1995).
//! Its ULA never gates the CPU clock — there is no memory contention,
//! no I/O contention, no internal-op contention. Programs that race the
//! beam on a real Spectrum have to be timed differently for the Pentagon.
//!
//! Crystal: 14 MHz, the 48K's. CPU clock: 3.5 MHz. Frame: 224 T-states/line
//! × 320 lines = 71,680 T, which lasts 20.48 ms: the Pentagon's 48.83 Hz
//! refresh. (14.336 MHz is the ZX Spectrum Next's VGA 50Hz Pentagon mode,
//! not the original machine; see the bus crate's `TIMING_PENTAGON`.)

use emu198x_bus_sinclair_zx_spectrum::MemoryBus;
use emu198x_bus_sinclair_zx_spectrum::Ula;
use emu198x_bus_sinclair_zx_spectrum::timing::{self, FrameTiming};
use emu198x_sinclair_zx_spectrum_ula::{self as ula_engine, UlaEngine};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct PentagonUla {
    #[serde(with = "saved_engine")]
    engine: UlaEngine,
}

/// The engine's saved form. The Pentagon never shows snow, so it keeps the form
/// without snow state that its first saves used, and they still load.
mod saved_engine {
    use super::ula_engine::{self, UlaEngine, without_snow};

    pub use without_snow::serialize;

    /// A restored engine has no timing, so give it the Pentagon's.
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<UlaEngine, D::Error> {
        let mut engine = without_snow::deserialize(from)?;
        engine.set_config(&ula_engine::CONFIG_PENTAGON);
        Ok(engine)
    }
}

impl PentagonUla {
    #[must_use]
    pub fn new() -> Self {
        Self {
            engine: UlaEngine::new(&ula_engine::CONFIG_PENTAGON),
        }
    }

    #[must_use]
    pub fn border_color(&self) -> u8 {
        self.engine.border
    }

    /// Reinstall the Pentagon timing config after a snapshot restore.
    ///
    /// `UlaEngine::config` is `#[serde(skip)]` and deserialises to the
    /// 48K fallback. The Pentagon's 320-line / no-contention timing
    /// differs from the 48K, so a restore that skipped this would resume
    /// with the wrong frame length and INT scanline. Mirrors the SOLID
    /// variants' `reattach_config`.
    pub fn reattach_config(&mut self) {
        self.engine.set_config(&ula_engine::CONFIG_PENTAGON);
    }
}

impl Default for PentagonUla {
    fn default() -> Self {
        Self::new()
    }
}

impl Ula for PentagonUla {
    fn tick(
        &mut self,
        memory: &dyn MemoryBus,
        _cpu_addr: u16,
        _cpu_mreq: bool,
        cpu_iorq: bool,
        // Pentagon has no contention and no snow effect.
        _cpu_rfsh: bool,
        framebuffer: &mut [u8],
    ) {
        self.engine.tick_rendering(memory, framebuffer, None);
        // No contention — CPU clock is always live.
        self.engine.cpu_clock = true;
        self.engine.track_z80_clock(cpu_iorq, false, false);
    }

    fn cpu_clock_active(&self) -> bool {
        true
    }

    fn interrupt_active(&self) -> bool {
        self.engine.int_active
    }

    fn floating_bus(&self) -> u8 {
        // Pentagon revisions vary on what unattached-port reads return.
        // Most emulators settle on $FF.
        0xFF
    }

    /// With no tape signal, bit 6 reads back the last speaker bit (bit 4)
    /// written, as on an Issue 3 48K.
    ///
    /// No primary source for the Pentagon's tape input is held. FUSE
    /// (`ula_write`) and ZEsarUX (`out_port_spectrum_fe_issue`) both give
    /// it the Issue 3 read-back, so this follows them.
    fn read_fe(&self, port: u16, keyboard: &[u8; 8]) -> u8 {
        let ear = if self.engine.beeper { 0x40 } else { 0x00 };
        (self.engine.read_fe(port, keyboard) & !0x40) | ear
    }

    fn write_fe(&mut self, val: u8) {
        self.engine.write_fe(val);
    }

    fn frame_timing(&self) -> &FrameTiming {
        &timing::TIMING_PENTAGON
    }

    fn end_frame(&mut self) {
        self.engine.end_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_timing_matches_pentagon_constants() {
        let u = PentagonUla::new();
        let t = u.frame_timing();
        assert_eq!(t.master_hz / u64::from(t.cpu_divisor), 3_500_000);
        assert_eq!(t.cpu_divisor, 4);
        assert_eq!(t.tstates_per_line, 224);
        assert_eq!(t.lines_per_frame, 320);
        assert_eq!(t.tstates_per_frame, 71_680);
        assert_eq!(t.contention_pattern, [0; 8]);
    }

    #[test]
    fn cpu_clock_is_always_active() {
        let u = PentagonUla::new();
        assert!(u.cpu_clock_active());
    }
}
