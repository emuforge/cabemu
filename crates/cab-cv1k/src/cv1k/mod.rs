//! Cave CV1000-B and CV1000-D boards (SH-3).

mod amm;
mod blend;
mod blitter;
pub mod board;
pub mod manifest;
mod nand;
mod rtc;
mod ymz770;

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

static DRIVERS: &[DriverFactory] = &[DriverFactory {
    driver_id: manifest::DRIVER_ID,
    family_name: "Cave CV1000",
    create: board::create_driver,
}];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    manifest::ROM_SETS.to_vec()
}

#[cfg(test)]
mod tests {
    use forge_state::{StateIo, Stateful};

    use super::{blitter::Blitter, nand::Nand, rtc::Rtc, ymz770::Ymz770};

    fn layout(part: &mut impl Stateful) -> u64 {
        let mut io = StateIo::probe();
        part.state(&mut io);
        io.shape_hash()
    }

    /// A change here is a change of the board's savestate section, `CV1K`: raise its version and
    /// keep reading the older one.
    #[test]
    fn the_savestate_layouts_are_the_ones_recorded() {
        assert_eq!(layout(&mut Blitter::new()), 9_907_852_186_940_518_894);
        assert_eq!(layout(&mut Nand::new(Vec::new())), 17_058_456_413_209_772_742);
        assert_eq!(layout(&mut Rtc::new()), 3_210_473_019_888_413_645);
        assert_eq!(layout(&mut Ymz770::new(Vec::new())), 791_454_548_456_990_656);
    }
}
