//! Shared Data East custom video, protection, decryption, IRQ, and audio building blocks.

pub mod decbac06;
pub mod deckarn;
pub mod decmxc06;
pub mod deco16ic;
pub mod deco_ace;
pub mod deco_audio;
pub mod deco_crypt;
pub mod deco_irq;
pub mod deco_prot;
pub mod decospr;
pub mod gfx;

pub use decbac06::DecoBac06;
pub use deckarn::DecoKarnSprites;
pub use decmxc06::DecoMxc06;
pub use deco_ace::DecoAce;
pub use deco_audio::{DecoHucSoundBoard, DecoHucSoundConfig, DecoMix, oki_bank_slice};
pub use deco_crypt::{
    bitswap8, bitswap16, deco56_decrypt_gfx, deco56_remap_gfx, deco74_decrypt_gfx,
    deco102_decrypt_cpu,
};
pub use deco_irq::DecoIrq;
pub use deco_prot::{DecoProtChip, DecoProtVariant};
pub use deco16ic::{Deco16Ic, Deco16Layer, Deco16Size, DecoLine, DecoLineStyle, DrawFlags};
pub use decospr::DecoSpr;
pub use gfx::{
    DecoScreen, DecodedGfx, RotaryStick, TrackballState, alpha_blend_rgba, deco_rmc3_channel,
    deco_rmc3_rgba, deco_xbgr888_rgba, init_rmc3_palette_from_prom, xbgr888_u32_to_rgba,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArcadePad, FrameInput};
    use forge_state::{StateIo, Stateful};

    #[test]
    fn commands_of_one_frame_reach_the_sound_cpu_one_after_the_other() {
        let mut line = deco_audio::Commands::default();
        let (mut latch, mut pending) = (0, false);
        for data in [1, 2, 3, 4] {
            line.send(data, &mut latch, &mut pending);
        }
        let mut read = Vec::new();
        for _ in 0..2 {
            line.deliver(&mut latch, &mut pending);
            read.push(latch);
            pending = false;
        }
        assert_eq!(read, [1, 2]);
        line.finish(&mut latch, &mut pending);
        assert_eq!((latch, pending), (4, true));
        pending = false;
        line.deliver(&mut latch, &mut pending);
        assert!(!pending);
    }

    #[test]
    fn deco_rmc3_resistor_weighting_matches_hardware() {
        assert_eq!(deco_rmc3_channel(0x0), 0x00);
        assert_eq!(deco_rmc3_channel(0x1), 0x0E);
        assert_eq!(deco_rmc3_channel(0x8), 0x8F);
        assert_eq!(deco_rmc3_channel(0xF), 0x0E + 0x1F + 0x43 + 0x8F);
        assert_eq!(deco_rmc3_rgba(0xF0F), [0xFF, 0x00, 0xFF, 0xFF]);
    }

    #[test]
    fn deco_prot_chip_config_region_latch_and_savestate_roundtrip() {
        let mut chip = DecoProtChip::new_deco104();
        // Map protection CS0 to upper region 0x1 (byte addresses 0x0800..0x0FFF)
        let (cs, snd) = chip.write_data(0x4002, 0x0001, 0xFFFF);
        assert_eq!(cs, 0);
        assert!(snd.is_none());

        // Write soundlatch port (0xA8 for DECO 104) inside CS0 region 0x1
        let (cs, snd) = chip.write_data(0x08A8, 0x005A, 0xFFFF);
        assert_eq!(cs, 1);
        assert_eq!(snd, Some(0x5A));
        assert!(chip.soundlatch_pending());

        // Immediate read of same address returns latched write unmodified
        let (val, cs) = chip.read_data(0x08A8, 0xFFFF, 0xFFFF, 0xFFFF);
        assert_eq!(cs, 1);
        assert_eq!(val, 0x005A);
        assert_eq!(chip.read_soundlatch(), 0x5A);
        assert!(!chip.soundlatch_pending());

        // Savestate roundtrip
        let mut saver = StateIo::save();
        chip.state(&mut saver);
        let bytes = saver.into_bytes();
        let mut restored = DecoProtChip::new_deco104();
        let mut loader = StateIo::load(bytes);
        restored.state(&mut loader);
        assert!(!restored.soundlatch_pending());
    }

    #[test]
    fn deco_irq_fires_raster_and_vblank_and_acknowledges() {
        let mut irq = DecoIrq::new();
        irq.scanline_w(120);
        irq.control_w(0x10); // unmasked, bit 4 targets raster1
        irq.step_scanline(120, 8, 247);
        assert_eq!(irq.active_ipl(3, 4, 5), 3);
        assert_eq!(irq.raster_irq_ack_r(), 0xFF);
        irq.control_w(0x00); // bit 4 clear targets raster2
        irq.step_scanline(120, 8, 247);
        assert_eq!(irq.active_ipl(3, 4, 5), 4);
        assert_eq!(irq.raster_irq_ack_r(), 0xFF);
        assert_eq!(irq.active_ipl(3, 4, 5), 0);

        irq.step_scanline(248, 8, 247);
        assert_eq!(irq.active_ipl(3, 4, 5), 5);
        irq.vblank_irq_ack_w();
        assert_eq!(irq.active_ipl(3, 4, 5), 0);
    }

    #[test]
    fn rotary_stick_supports_shoulders_and_right_analog_stick() {
        let mut rot = RotaryStick::new();
        let mut inp = FrameInput::default();
        inp.pads[0] = ArcadePad(ArcadePad::BTN6); // CW
        rot.update(&inp, 0);
        assert_eq!(rot.pos, 1);

        // Right stick straight down (-Y) -> position 6 (180 degrees)
        inp.pads[0] = ArcadePad(0);
        inp.axes[0] = [0, 0, 0, -30_000];
        rot.update(&inp, 0);
        assert_eq!(rot.pos, 6);
        assert_eq!(rot.active_low_mask(), !(1u16 << 6) & 0x0FFF);
    }

    #[test]
    fn deco_ace_fade_and_dma_update_palette() {
        let mut ace = DecoAce::new();
        ace.buffered_palette16_w(0, 0x00FF, 0xFFFF); // B = 0xFF
        ace.buffered_palette16_w(1, 0x8040, 0xFFFF); // G = 0x80, R = 0x40
        ace.palette_dma_w();
        assert_eq!(ace.palette.get(2048), [0x40, 0x80, 0xFF, 0xFF]);
        assert_eq!(ace.palette.get(0), [0x40, 0x80, 0xFF, 0xFF]);

        // Full fade to black (PT = 0, ST = 255, mode = 0x1100)
        ace.ace_w(0x23, 255, 0xFFFF);
        ace.ace_w(0x24, 255, 0xFFFF);
        ace.ace_w(0x25, 255, 0xFFFF);
        ace.ace_w(0x26, 0x1100, 0xFFFF);
        assert_eq!(ace.palette.get(0), [0, 0, 0, 0xFF]);
    }
}
