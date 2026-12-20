//! The boards' interrupt chip on the processor's bus and clock: a raster line, vertical blank and two
//! light guns, with their state to read.
//!
//! From MAME 0.289's `deco_irq.cpp` (BSD-3-Clause, Dirk Best), around `cab-dataeast`'s [`DecoIrq`]. What
//! follows is not in MAME, and is from how Locked 'n Loaded's program uses the chip: register 2 reads
//! the beam's line (the gun interrupt's handler stores it as the gun's, and the first raster line
//! after the program starts to look for the guns comes from it), and control bit 3 masks the guns (it is
//! set while the program looks for them itself at each raster line, and cleared where it
//! answers both guns first).

use cab_dataeast::dataeast::shared::DecoIrq;
use forge_state::{StateIo, Stateful};

use super::beam::Beam;

/// The visible raster lines.
const SHOWN: std::ops::Range<u32> = 8..248;

/// The chip.
#[derive(Clone, Debug)]
pub struct Raster {
    chip: DecoIrq,
    /// The line where each gun sees the beam, if it does, and whether it has since it was answered.
    guns: [(Option<u32>, bool); 2],
    guns_masked: bool,
    /// A register changed: the next event has to be worked out again.
    pub replan: bool,
}

impl Default for Raster {
    fn default() -> Self {
        Self { chip: DecoIrq::new(), guns: [(None, false); 2], guns_masked: true, replan: false }
    }
}

impl Raster {
    /// The processor reads register `at`.
    pub fn read(&mut self, at: usize, beam: &Beam, now: u64) -> u8 {
        match at & 3 {
            1 => self.chip.scanline_r(),
            2 => {
                self.replan = true;
                self.chip.raster_irq_ack();
                beam.position(now).0 as u8
            }
            3 => {
                let (line, along) = beam.position(now);
                let hblank = along >= 723;
                let gun = u8::from(self.gun()) << 6;
                0x80 | gun | self.chip.status_r(!SHOWN.contains(&line)) | u8::from(hblank)
            }
            _ => 0,
        }
    }

    /// The processor writes `data` to register `at`.
    pub fn write(&mut self, at: usize, data: u8) {
        match at & 3 {
            0 => {
                self.chip.control_w(data);
                self.guns_masked = data & 8 != 0;
            }
            1 => self.chip.scanline_w(data),
            2 => self.chip.vblank_irq_ack_w(),
            _ => {}
        }
        self.replan = true;
    }

    /// Vertical blank starts.
    pub fn vblank(&mut self) {
        (self.chip.vblank_irq, self.chip.vblank_line) = (true, true);
    }

    /// Points gun `n` at raster line `line`, or away from the screen.
    pub fn aim_gun(&mut self, n: usize, line: Option<u32>) {
        self.guns[n].0 = line;
    }

    /// Whether gun `n` has seen the beam since it was last answered.
    #[must_use]
    pub const fn gun_seen(&self, n: usize) -> bool {
        self.guns[n].1
    }

    /// The processor answers gun `n`.
    pub fn answer_gun(&mut self, n: usize) {
        self.guns[n].1 = false;
        self.replan = true;
    }

    /// Whether the guns hold the interrupt line.
    const fn gun(&self) -> bool {
        !self.guns_masked && (self.guns[0].1 || self.guns[1].1)
    }

    /// Whether the interrupt line is held.
    #[inline(always)]
    #[must_use]
    pub const fn line(&self) -> bool {
        self.chip.raster2_line || self.chip.vblank_line || self.gun()
    }

    /// The next cycle after `now` where the chip has something to do, and whether it is at a raster
    /// line and not the end of the frame.
    #[must_use]
    pub fn next_event(&self, beam: &Beam, now: u64) -> (u64, bool) {
        let raster = u32::from(self.chip.raster_irq_scanline);
        let mut next = (beam.end(), false);
        let raster = (!self.chip.raster_irq_masked).then_some(raster);
        for line in [raster, self.guns[0].0, self.guns[1].0].into_iter().flatten() {
            if SHOWN.contains(&line) {
                let at = beam.line_start(line);
                if at > now && at < next.0 {
                    next = (at, true);
                }
            }
        }
        next
    }

    /// The beam has come to the event at cycle `at`.
    pub fn event(&mut self, beam: &Beam, at: u64) {
        let line = beam.position(at).0;
        self.chip.step_scanline(line as u16, 8, 247);
        for gun in &mut self.guns {
            gun.1 |= gun.0 == Some(line);
        }
    }
}

impl Stateful for Raster {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.guns_masked.state(io);
        for (line, seen) in &mut self.guns {
            line.state(io);
            seen.state(io);
        }
    }
}
