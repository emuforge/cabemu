//! Developer views of a CPS-3 game's own program, for `cabemu-dev cps3`.
//!
//! Everything here reads only the game's SIMMs (game data). Nothing reads or runs a
//! CPS-3 boot program: the board's own program is ours (`cps3_bios`).

use cab_rom::LoadedRomSet;

use super::cps3::cps3_mask;
use super::cps3_manifest::meta_for;

/// The program SIMMs (SIMM1 at `0x0600_0000`, SIMM2 at `0x0680_0000`) as the CPU reads
/// them: chips interleaved per word, decrypted with the set's keys where the set's
/// encryption mode applies to data reads.
///
/// Returns `None` when the set's SIMM1 chips are not in its zip.
#[must_use]
pub fn program_image(rom_set: &LoadedRomSet) -> Option<Vec<u8>> {
    let meta = meta_for(rom_set.desc.shortname);
    let mut out = vec![0xFFu8; 0x100_0000];
    let mut any = false;
    for (slot, &count) in meta.simms.chips[..2].iter().enumerate() {
        if count < 4 {
            continue;
        }
        let chips: Vec<Option<&[u8]>> =
            (0..4).map(|c| rom_set.region(&format!("simm{}.{c}", slot + 1))).collect();
        if chips.iter().all(Option::is_none) {
            continue;
        }
        any = true;
        let base = slot * 0x80_0000;
        for i in 0..0x20_0000usize {
            for (c, chip) in chips.iter().enumerate() {
                out[base + i * 4 + c] = chip.and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
            }
        }
    }
    if !any {
        return None;
    }
    if meta.alt_encryption == 0 {
        for (idx, w) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let addr = 0x0600_0000u32 + (idx as u32) * 4;
            let v = u32::from_be_bytes(*w) ^ cps3_mask(addr, meta.key1, meta.key2, 0);
            *w = v.to_be_bytes();
        }
    }
    Some(out)
}

/// One line per instruction of `image` (CPU base `base`) from `addr`, with the literal that
/// each `@(disp,PC)` load reads.
#[must_use]
pub fn disasm_lines(image: &[u8], base: u32, addr: u32, count: usize) -> Vec<String> {
    let word = |a: u32, size: u8| -> Option<u32> {
        let o = a.checked_sub(base)? as usize;
        match size {
            2 => image.get(o..o + 2).map(|b| u32::from(u16::from_be_bytes([b[0], b[1]]))),
            _ => image.get(o..o + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])),
        }
    };
    let mut out = Vec::with_capacity(count);
    let mut pc = addr & !1;
    for _ in 0..count {
        let Some(op) = word(pc, 2) else { break };
        let op = op as u16;
        let mut line = format!("{pc:08X}: {op:04X}  {}", forge_sh2::disasm::disasm(op, pc));
        if let Some((a, size)) = forge_sh2::disasm::pc_relative_load(op, pc)
            && let Some(v) = word(a, size)
        {
            line.push_str(&format!("    ; = 0x{v:08X}"));
        }
        out.push(line);
        pc = pc.wrapping_add(2);
    }
    out
}

pub use super::cps3::watch::{Event, Kind, Report};

/// Starts the set on our boot program and notes what the game does at the boundary over
/// `frames` frames (see [`Kind`]), with input from `input_for(frame)`. `pokes` change bytes
/// of our boot program first (CPU view), for experiments; `shots_at` keeps pictures; `erase`
/// starts with blank SIMMs (a CD set is then installed from its CD at load).
///
/// # Errors
/// Returns an error if the driver does not start.
pub fn watch(
    rom_set: &LoadedRomSet,
    frames: usize,
    input_for: &dyn Fn(usize) -> cab_board::FrameInput,
    pokes: &[(u32, u8)],
    shots_at: &[usize],
    erase: bool,
) -> Result<Report, String> {
    let mut drv =
        super::cps3::Cps3Driver::new_with(rom_set, &cab_board::DriverConfig::default(), !erase)?;
    drv.poke_boot_flash(pokes);
    Ok(super::cps3::watch::run(&mut drv, frames, input_for, shots_at))
}

/// What `install_check` found.
#[derive(Debug)]
pub struct InstallCheck {
    /// Host time to start the set with blank SIMMs, which installs it from the CD.
    pub load_seconds: f64,
    /// Bytes of the program SIMMs, and of the graphics and sound SIMMs, that differ from
    /// the set's dumps.
    pub diff_main: usize,
    /// See [`Self::diff_main`].
    pub diff_gfx: usize,
    /// The first differing offsets (program image, graphics image).
    pub first_diff: (Option<usize>, Option<usize>),
}

/// Starts a CD set whose zip holds SIMM dumps twice: with blank SIMMs, so our boot
/// program installs the game from the CD at load, and with the dumps; compares the two.
///
/// # Errors
/// Returns an error if a driver does not start.
pub fn install_check(rom_set: &LoadedRomSet) -> Result<InstallCheck, String> {
    let cfg = cab_board::DriverConfig::default();
    let t0 = std::time::Instant::now();
    let installed = super::cps3::Cps3Driver::new_with(rom_set, &cfg, false)?;
    let load_seconds = t0.elapsed().as_secs_f64();
    let dumped = super::cps3::Cps3Driver::new_with(rom_set, &cfg, true)?;
    let (m, g) = installed.simms();
    let (dm, dg) = dumped.simms();
    let diff = |a: &[u8], b: &[u8]| {
        let n = a.iter().zip(b).filter(|(x, y)| x != y).count();
        (n, a.iter().zip(b).position(|(x, y)| x != y))
    };
    let (diff_main, f0) = diff(m, dm);
    let (diff_gfx, f1) = diff(g, dg);
    Ok(InstallCheck { load_seconds, diff_main, diff_gfx, first_diff: (f0, f1) })
}
