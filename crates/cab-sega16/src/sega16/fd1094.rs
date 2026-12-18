//! Hitachi FD1094 stateful encrypted Motorola 68000 decryption.
//!
//! Derived from audited MAME `mame0289` (`src/mame/sega/fd1094.cpp`, BSD-3-Clause,
//! Nicola Salmoria, Andreas Naive, and Charles MacDonald).

use forge_state::{StateIo, Stateful};

#[rustfmt::skip]
const MASKED_OPCODES: &[u16] = &[
    0x013A,0x033A,0x053A,0x073A,0x083A,0x093A,0x0B3A,0x0D3A,0x0F3A,
    0x103A,0x10BA,0x10FA,0x113A,0x117A,0x11BA,0x11FA,
    0x123A,0x12BA,0x12FA,0x133A,0x137A,0x13BA,0x13FA,
    0x143A,0x14BA,0x14FA,0x153A,0x157A,0x15BA,
    0x163A,0x16BA,0x16FA,0x173A,0x177A,0x17BA,
    0x183A,0x18BA,0x18FA,0x193A,0x197A,0x19BA,
    0x1A3A,0x1ABA,0x1AFA,0x1B3A,0x1B7A,0x1BBA,
    0x1C3A,0x1CBA,0x1CFA,0x1D3A,0x1D7A,0x1DBA,
    0x1E3A,0x1EBA,0x1EFA,0x1F3A,0x1F7A,0x1FBA,
    0x203A,0x207A,0x20BA,0x20FA,0x213A,0x217A,0x21BA,0x21FA,
    0x223A,0x227A,0x22BA,0x22FA,0x233A,0x237A,0x23BA,0x23FA,
    0x243A,0x247A,0x24BA,0x24FA,0x253A,0x257A,0x25BA,
    0x263A,0x267A,0x26BA,0x26FA,0x273A,0x277A,0x27BA,
    0x283A,0x287A,0x28BA,0x28FA,0x293A,0x297A,0x29BA,
    0x2A3A,0x2A7A,0x2ABA,0x2AFA,0x2B3A,0x2B7A,0x2BBA,
    0x2C3A,0x2C7A,0x2CBA,0x2CFA,0x2D3A,0x2D7A,0x2DBA,
    0x2E3A,0x2E7A,0x2EBA,0x2EFA,0x2F3A,0x2F7A,0x2FBA,
    0x303A,0x307A,0x30BA,0x30FA,0x313A,0x317A,0x31BA,0x31FA,
    0x323A,0x327A,0x32BA,0x32FA,0x333A,0x337A,0x33BA,0x33FA,
    0x343A,0x347A,0x34BA,0x34FA,0x353A,0x357A,0x35BA,
    0x363A,0x367A,0x36BA,0x36FA,0x373A,0x377A,0x37BA,
    0x383A,0x387A,0x38BA,0x38FA,0x393A,0x397A,0x39BA,
    0x3A3A,0x3A7A,0x3ABA,0x3AFA,0x3B3A,0x3B7A,0x3BBA,
    0x3C3A,0x3C7A,0x3CBA,0x3CFA,0x3D3A,0x3D7A,0x3DBA,
    0x3E3A,0x3E7A,0x3EBA,0x3EFA,0x3F3A,0x3F7A,0x3FBA,
    0x41BA,0x43BA,0x44FA,0x45BA,0x46FA,0x47BA,0x49BA,0x4BBA,0x4CBA,0x4CFA,0x4DBA,0x4FBA,
    0x803A,0x807A,0x80BA,0x80FA,0x81FA,
    0x823A,0x827A,0x82BA,0x82FA,0x83FA,
    0x843A,0x847A,0x84BA,0x84FA,0x85FA,
    0x863A,0x867A,0x86BA,0x86FA,0x87FA,
    0x883A,0x887A,0x88BA,0x88FA,0x89FA,
    0x8A3A,0x8A7A,0x8ABA,0x8AFA,0x8BFA,
    0x8C3A,0x8C7A,0x8CBA,0x8CFA,0x8DFA,
    0x8E3A,0x8E7A,0x8EBA,0x8EFA,0x8FFA,
    0x903A,0x907A,0x90BA,0x90FA,0x91FA,
    0x923A,0x927A,0x92BA,0x92FA,0x93FA,
    0x943A,0x947A,0x94BA,0x94FA,0x95FA,
    0x963A,0x967A,0x96BA,0x96FA,0x97FA,
    0x983A,0x987A,0x98BA,0x98FA,0x99FA,
    0x9A3A,0x9A7A,0x9ABA,0x9AFA,0x9BFA,
    0x9C3A,0x9C7A,0x9CBA,0x9CFA,0x9DFA,
    0x9E3A,0x9E7A,0x9EBA,0x9EFA,0x9FFA,
    0xB03A,0xB07A,0xB0BA,0xB0FA,0xB1FA,
    0xB23A,0xB27A,0xB2BA,0xB2FA,0xB3FA,
    0xB43A,0xB47A,0xB4BA,0xB4FA,0xB5FA,
    0xB63A,0xB67A,0xB6BA,0xB6FA,0xB7FA,
    0xB83A,0xB87A,0xB8BA,0xB8FA,0xB9FA,
    0xBA3A,0xBA7A,0xBABA,0xBAFA,0xBBFA,
    0xBC3A,0xBC7A,0xBCBA,0xBCFA,0xBDFA,
    0xBE3A,0xBE7A,0xBEBA,0xBEFA,0xBFFA,
    0xC03A,0xC07A,0xC0BA,0xC0FA,0xC1FA,
    0xC23A,0xC27A,0xC2BA,0xC2FA,0xC3FA,
    0xC43A,0xC47A,0xC4BA,0xC4FA,0xC5FA,
    0xC63A,0xC67A,0xC6BA,0xC6FA,0xC7FA,
    0xC83A,0xC87A,0xC8BA,0xC8FA,0xC9FA,
    0xCA3A,0xCA7A,0xCABA,0xCAFA,0xCBFA,
    0xCC3A,0xCC7A,0xCCBA,0xCCFA,0xCDFA,
    0xCE3A,0xCE7A,0xCEBA,0xCEFA,0xCFFA,
    0xD03A,0xD07A,0xD0BA,0xD0FA,0xD1FA,
    0xD23A,0xD27A,0xD2BA,0xD2FA,0xD3FA,
    0xD43A,0xD47A,0xD4BA,0xD4FA,0xD5FA,
    0xD63A,0xD67A,0xD6BA,0xD6FA,0xD7FA,
    0xD83A,0xD87A,0xD8BA,0xD8FA,0xD9FA,
    0xDA3A,0xDA7A,0xDABA,0xDAFA,0xDBFA,
    0xDC3A,0xDC7A,0xDCBA,0xDCFA,0xDDFA,
    0xDE3A,0xDE7A,0xDEBA,0xDEFA,0xDFFA,
];

#[inline]
const fn bit(v: u8, n: u8) -> u8 {
    (v >> n) & 1
}

#[inline]
#[allow(clippy::too_many_arguments)]
const fn bitswap16(
    v: u16,
    b15: u8,
    b14: u8,
    b13: u8,
    b12: u8,
    b11: u8,
    b10: u8,
    b9: u8,
    b8: u8,
    b7: u8,
    b6: u8,
    b5: u8,
    b4: u8,
    b3: u8,
    b2: u8,
    b1: u8,
    b0: u8,
) -> u16 {
    (((v >> b15) & 1) << 15)
        | (((v >> b14) & 1) << 14)
        | (((v >> b13) & 1) << 13)
        | (((v >> b12) & 1) << 12)
        | (((v >> b11) & 1) << 11)
        | (((v >> b10) & 1) << 10)
        | (((v >> b9) & 1) << 9)
        | (((v >> b8) & 1) << 8)
        | (((v >> b7) & 1) << 7)
        | (((v >> b6) & 1) << 6)
        | (((v >> b5) & 1) << 5)
        | (((v >> b4) & 1) << 4)
        | (((v >> b3) & 1) << 3)
        | (((v >> b2) & 1) << 2)
        | (((v >> b1) & 1) << 1)
        | ((v >> b0) & 1)
}

const FETCH_CACHE_SIZE: usize = 4096;
const FETCH_CACHE_MASK: usize = FETCH_CACHE_SIZE - 1;

/// Stateful Hitachi FD1094 decryption unit.
#[derive(Clone, Debug)]
pub struct Fd1094 {
    key: [u8; 0x2000],
    gkeys: [[u8; 3]; 256],
    masked_lookup: [[u8; 4096]; 2],
    cache_tag: Vec<u64>,
    cache_val: Vec<u16>,
    state: u8,
    irq_mode: bool,
    // Instruction-boundary tracking for CMPI.L #$xxxxFFFF, D0 and RTE.
    opcode_pc: u32,
    pending_rte: bool,
    pending_cmpil_pc: u32,
    cmpil_hi: u16,
    cmpil_has_hi: bool,
    pending_state_cmd: u16,
    has_pending_state_cmd: bool,
}

impl Fd1094 {
    /// Creates an FD1094 decoder initialized from an 8 KiB `.key` ROM.
    #[must_use]
    pub fn new(key_bytes: &[u8]) -> Self {
        let mut key = [0u8; 0x2000];
        let copy_len = key_bytes.len().min(key.len());
        key[..copy_len].copy_from_slice(&key_bytes[..copy_len]);

        let mut masked_lookup = [[0u8; 4096]; 2];
        for &opcode in MASKED_OPCODES {
            let idx = (opcode >> 4) as usize;
            let mask = 1u8 << ((opcode >> 1) & 7);
            masked_lookup[0][idx] |= mask;
            masked_lookup[1][idx] |= mask;
        }
        for opcode in (0u32..65536).step_by(2) {
            let op = opcode as u16;
            if (op & 0xFF80) == 0x4E80 || (op & 0xF0F8) == 0x50C8 || (op & 0xF000) == 0x6000 {
                let idx = (op >> 4) as usize;
                masked_lookup[1][idx] |= 1u8 << ((op >> 1) & 7);
            }
        }

        let mut gkeys = [[0u8; 3]; 256];
        for (s, slot) in gkeys.iter_mut().enumerate() {
            let state = s as u8;
            let mut gkey1 = key[1];
            let mut gkey2 = key[2];
            let mut gkey3 = key[3];
            if (state & 0x01) != 0 {
                gkey1 ^= 0x04;
                gkey2 ^= 0x80;
                gkey3 ^= 0x80;
            }
            if (state & 0x02) != 0 {
                gkey1 ^= 0x01;
                gkey2 ^= 0x10;
                gkey3 ^= 0x01;
            }
            if (state & 0x04) != 0 {
                gkey1 ^= 0x80;
                gkey2 ^= 0x40;
                gkey3 ^= 0x04;
            }
            if (state & 0x08) != 0 {
                gkey1 ^= 0x20;
                gkey2 ^= 0x02;
                gkey3 ^= 0x20;
            }
            if (state & 0x10) != 0 {
                gkey1 ^= 0x02;
                gkey1 ^= 0x40;
                gkey2 ^= 0x08;
            }
            if (state & 0x20) != 0 {
                gkey1 ^= 0x08;
                gkey3 ^= 0x08;
                gkey3 ^= 0x10;
            }
            if (state & 0x40) != 0 {
                gkey1 ^= 0x10;
                gkey2 ^= 0x20;
                gkey2 ^= 0x04;
            }
            if (state & 0x80) != 0 {
                gkey2 ^= 0x01;
                gkey3 ^= 0x02;
                gkey3 ^= 0x40;
            }
            *slot = [gkey1, gkey2, gkey3];
        }

        Self {
            key,
            gkeys,
            masked_lookup,
            cache_tag: vec![u64::MAX; FETCH_CACHE_SIZE],
            cache_val: vec![0u16; FETCH_CACHE_SIZE],
            state: 0,
            irq_mode: false,
            opcode_pc: u32::MAX,
            pending_rte: false,
            pending_cmpil_pc: u32::MAX,
            cmpil_hi: 0,
            cmpil_has_hi: false,
            pending_state_cmd: 0,
            has_pending_state_cmd: false,
        }
    }

    /// Resets the FD1094 state machine to state `0x00` and exits IRQ mode.
    pub fn reset(&mut self) {
        self.state = 0;
        self.irq_mode = false;
        self.opcode_pc = u32::MAX;
        self.pending_rte = false;
        self.pending_cmpil_pc = u32::MAX;
        self.cmpil_hi = 0;
        self.cmpil_has_hi = false;
        self.pending_state_cmd = 0;
        self.has_pending_state_cmd = false;
    }

    /// Returns the currently active decryption state (`key[0]` in IRQ mode, else `state`).
    #[inline]
    #[must_use]
    pub const fn active_state(&self) -> u8 {
        if self.irq_mode { self.key[0] } else { self.state }
    }

    /// Applies a `CMPI.L #$xxxxFFFF, D0` state transition command (`newstate = imm >> 16`).
    pub fn change_state(&mut self, newstate: u16) {
        match newstate & 0x0300 {
            0x0000 => self.state = (newstate & 0xFF) as u8,
            0x0100 => {
                self.state = (newstate & 0xFF) as u8;
                self.irq_mode = false;
            }
            0x0200 => self.irq_mode = true,
            0x0300 => self.irq_mode = false,
            _ => {}
        }
    }

    /// Enters IRQ decryption mode (called on MC68000 interrupt acknowledge).
    #[inline]
    pub fn on_irq(&mut self) {
        self.irq_mode = true;
    }

    /// Exits IRQ decryption mode (called when MC68000 executes `RTE`).
    #[inline]
    pub fn on_rte(&mut self) {
        self.irq_mode = false;
    }

    /// Records the exact instruction PC right before `forge_m68000::Cpu::step`.
    #[inline]
    pub fn begin_instruction(&mut self, pc: u32) {
        self.opcode_pc = pc & 0x00FF_FFFE;
        self.pending_rte = false;
        self.pending_cmpil_pc = u32::MAX;
        self.cmpil_has_hi = false;
        self.has_pending_state_cmd = false;
    }

    /// Observes a decrypted word fetched during `Bus::fetch_word` to detect
    /// `RTE` (`0x4E73`) and `CMPI.L #$xxxxFFFF, D0` (`0x0C80`).
    #[inline]
    pub fn observe_fetch(&mut self, addr: u32, word: u16) {
        let a = addr & 0x00FF_FFFE;
        if a == self.opcode_pc {
            if word == 0x4E73 {
                self.pending_rte = true;
            } else if word == 0x0C80 {
                self.pending_cmpil_pc = a.wrapping_add(2);
                self.cmpil_has_hi = false;
            }
        } else if self.pending_cmpil_pc != u32::MAX {
            if a == self.pending_cmpil_pc {
                self.cmpil_hi = word;
                self.cmpil_has_hi = true;
            } else if self.cmpil_has_hi && a == self.pending_cmpil_pc.wrapping_add(2) {
                if word == 0xFFFF {
                    self.pending_state_cmd = self.cmpil_hi;
                    self.has_pending_state_cmd = true;
                }
                self.pending_cmpil_pc = u32::MAX;
                self.cmpil_has_hi = false;
            }
        }
    }

    /// Applies any pending `RTE` or `CMPI.L #$xxxxFFFF, D0` transition right after `Cpu::step`.
    #[inline]
    pub fn end_instruction(&mut self) {
        if self.pending_rte {
            self.pending_rte = false;
            self.on_rte();
        }
        if self.has_pending_state_cmd {
            self.has_pending_state_cmd = false;
            let cmd = self.pending_state_cmd;
            self.change_state(cmd);
        }
    }

    /// Decrypts the reset initial SSP (`0x000000`) and PC (`0x000004`) vectors from raw ROM bytes.
    #[must_use]
    pub fn decrypt_reset_vectors(&self, rom: &[u8]) -> (u32, u32) {
        if rom.len() < 8 {
            return (0, 0);
        }
        let w0 = self.decrypt_one(0, u16::from_be_bytes([rom[0], rom[1]]), 0, true);
        let w1 = self.decrypt_one(1, u16::from_be_bytes([rom[2], rom[3]]), 0, true);
        let w2 = self.decrypt_one(2, u16::from_be_bytes([rom[4], rom[5]]), 0, true);
        let w3 = self.decrypt_one(3, u16::from_be_bytes([rom[6], rom[7]]), 0, true);
        let ssp = (u32::from(w0) << 16) | u32::from(w1);
        let pc = (u32::from(w2) << 16) | u32::from(w3);
        (ssp, pc)
    }

    /// Decrypts a single 16-bit opcode word at 24-bit byte address `byte_addr` using the active state.
    #[inline]
    #[must_use]
    pub fn decrypt_fetch(&self, byte_addr: u32, raw_word: u16) -> u16 {
        let word_addr = (byte_addr & 0x00FF_FFFE) >> 1;
        let state = self.active_state();
        self.decrypt_one(word_addr, raw_word, state, byte_addr < 8)
    }

    /// Decrypts a single 16-bit opcode word at 24-bit byte address `byte_addr` using the active
    /// state, backed by a direct-mapped cache keyed on `(state, aligned_addr, raw_word)`.
    #[inline]
    pub fn decrypt_fetch_cached(&mut self, byte_addr: u32, raw_word: u16) -> u16 {
        let aligned = byte_addr & 0x00FF_FFFE;
        let state = self.active_state();
        let tag = (u64::from(state) << 40) | (u64::from(aligned) << 16) | u64::from(raw_word);
        let slot =
            (((aligned >> 1) as usize) ^ ((usize::from(state) & 0x1F) << 7)) & FETCH_CACHE_MASK;
        if self.cache_tag[slot] == tag {
            return self.cache_val[slot];
        }
        let dec = self.decrypt_one(aligned >> 1, raw_word, state, aligned < 8);
        self.cache_tag[slot] = tag;
        self.cache_val[slot] = dec;
        dec
    }

    /// Core FD1094 16-bit word decryption for word address `address` (`byte_addr / 2`).
    #[must_use]
    pub fn decrypt_one(&self, address: u32, mut val: u16, state: u8, vector_fetch: bool) -> u16 {
        let [mut gkey1, mut gkey2, mut gkey3] = self.gkeys[usize::from(state)];

        let mainkey = if (address & 0x0FFC) == 0 && address >= 4 {
            self.key[((address & 0x1FFF) | 0x1000) as usize]
        } else {
            self.key[(address & 0x1FFF) as usize]
        };

        let mut key_f = if (address & 0x1000) != 0 { bit(mainkey, 7) } else { bit(mainkey, 6) };

        if vector_fetch {
            if address <= 3 {
                gkey3 = 0x00;
            }
            if address <= 2 {
                gkey2 = 0x00;
            }
            if address <= 1 {
                gkey1 = 0x00;
                key_f = 0;
            }
        }

        let global_xor0 = 1 ^ bit(gkey1, 5);
        let global_xor1 = 1 ^ bit(gkey1, 2);
        let global_swap2 = 1 ^ bit(gkey1, 0);

        let global_swap0a = 1 ^ bit(gkey2, 5);
        let global_swap0b = 1 ^ bit(gkey2, 2);

        let global_swap3 = 1 ^ bit(gkey3, 6);
        let global_swap1 = 1 ^ bit(gkey3, 4);
        let global_swap4 = 1 ^ bit(gkey3, 2);

        let key_0a = bit(mainkey, 0) ^ bit(gkey3, 1);
        let key_0b = bit(mainkey, 0) ^ bit(gkey1, 7);
        let key_0c = bit(mainkey, 0) ^ bit(gkey1, 1);

        let key_1a = bit(mainkey, 1) ^ bit(gkey2, 7);
        let key_1b = bit(mainkey, 1) ^ bit(gkey1, 3);

        let key_2a = bit(mainkey, 2) ^ bit(gkey3, 7);
        let key_2b = bit(mainkey, 2) ^ bit(gkey1, 4);

        let key_3a = bit(mainkey, 3) ^ bit(gkey2, 0);
        let key_3b = bit(mainkey, 3) ^ bit(gkey3, 3);

        let key_4a = bit(mainkey, 4) ^ bit(gkey2, 3);
        let key_4b = bit(mainkey, 4) ^ bit(gkey3, 0);

        let key_5a = bit(mainkey, 5) ^ bit(gkey3, 5);
        let key_5b = bit(mainkey, 5) ^ bit(gkey1, 6);

        let key_6a = bit(mainkey, 6) ^ bit(gkey2, 1);
        let key_6b = bit(mainkey, 6) ^ bit(gkey2, 6);

        let key_7a = bit(mainkey, 7) ^ bit(gkey2, 4);

        if (val & 0x8000) != 0 {
            val = bitswap16(val, 15, 9, 10, 13, 3, 12, 0, 14, 6, 5, 2, 11, 8, 1, 4, 7);
            if global_xor1 == 0 && (!val & 0x0800) != 0 {
                val ^= 0x3002;
            }
            if (!val & 0x0020) != 0 {
                val ^= 0x0044;
            }
            if key_1b == 0 && (!val & 0x0400) != 0 {
                val ^= 0x0890;
            }
            if global_swap2 == 0 && key_0c == 0 {
                val ^= 0x0308;
            }
            val ^= 0x6561;
            if key_2b == 0 {
                val = bitswap16(val, 15, 10, 13, 12, 11, 14, 9, 8, 7, 6, 0, 4, 3, 2, 1, 5);
            }
        }

        if (val & 0x4000) != 0 {
            val = bitswap16(val, 13, 14, 7, 0, 8, 6, 4, 2, 1, 15, 3, 11, 12, 10, 5, 9);
            if global_xor0 == 0 && (val & 0x0010) != 0 {
                val ^= 0x0468;
            }
            if key_3a == 0 && (val & 0x0100) != 0 {
                val ^= 0x0081;
            }
            if key_6a == 0 && (val & 0x0004) != 0 {
                val ^= 0x0100;
            }
            if key_5b == 0 && key_0b == 0 {
                val ^= 0x3012;
            }
            val ^= 0x3523;
            if global_swap0b == 0 {
                val = bitswap16(val, 2, 14, 13, 12, 9, 10, 11, 8, 7, 6, 5, 4, 3, 15, 1, 0);
            }
        }

        if (val & 0x2000) != 0 {
            val = bitswap16(val, 10, 2, 13, 7, 8, 0, 3, 14, 6, 15, 1, 11, 9, 4, 5, 12);
            if key_4a == 0 && (val & 0x0800) != 0 {
                val ^= 0x010C;
            }
            if key_1a == 0 && (val & 0x0080) != 0 {
                val ^= 0x1000;
            }
            if key_7a == 0 && (val & 0x0400) != 0 {
                val ^= 0x0A21;
            }
            if key_4b == 0 && key_0a == 0 {
                val ^= 0x0080;
            }
            if global_swap0a == 0 && key_6b == 0 {
                val ^= 0xC000;
            }
            val ^= 0x99A5;
            if key_5b == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 11, 1, 9, 8, 7, 10, 5, 6, 3, 2, 4, 0);
            }
        }

        if (val & 0xE000) != 0 {
            val = bitswap16(val, 15, 13, 14, 5, 6, 0, 9, 10, 4, 11, 1, 2, 12, 3, 7, 8);
            val ^= 0x17FF;
            if global_swap4 == 0 {
                val = bitswap16(val, 15, 14, 13, 6, 11, 10, 9, 5, 7, 12, 8, 4, 3, 2, 1, 0);
            }
            if global_swap3 == 0 {
                val = bitswap16(val, 13, 15, 14, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
            }
            if global_swap2 == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 11, 2, 9, 8, 10, 6, 5, 4, 3, 0, 1, 7);
            }
            if key_3b == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 11, 10, 4, 8, 7, 6, 5, 9, 1, 2, 3, 0);
            }
            if key_2a == 0 {
                val = bitswap16(val, 13, 14, 15, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
            }
            if global_swap1 == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 9, 8, 11, 10, 7, 6, 5, 4, 3, 2, 1, 0);
            }
            if key_5a == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 11, 10, 9, 8, 4, 5, 7, 6, 3, 2, 1, 0);
            }
            if global_swap0a == 0 {
                val = bitswap16(val, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 0, 3, 2, 1);
            }
        }

        val = bitswap16(val, 12, 15, 14, 13, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);

        if (val & 0xB080) == 0x8000 {
            val ^= 0x4000;
        }
        if (val & 0xF000) == 0xC000 {
            val ^= 0x0080;
        }
        if (val & 0xB100) == 0x0000 {
            val ^= 0x4000;
        }

        if ((self.masked_lookup[key_f as usize][(val >> 4) as usize] >> ((val >> 1) & 7)) & 1) != 0
        {
            val = 0xFFFF;
        }

        val
    }
}

impl Stateful for Fd1094 {
    fn state(&mut self, io: &mut StateIo) {
        self.state.state(io);
        self.irq_mode.state(io);
        self.opcode_pc.state(io);
        self.pending_rte.state(io);
        self.pending_cmpil_pc.state(io);
        self.cmpil_hi.state(io);
        self.cmpil_has_hi.state(io);
        self.pending_state_cmd.state(io);
        self.has_pending_state_cmd.state(io);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fd1094_state_transitions_and_irq_mode() {
        let mut key = vec![0x00u8; 0x2000];
        key[0] = 0xF1; // IRQ state (like shinobi2)
        let mut fd = Fd1094::new(&key);
        assert_eq!(fd.active_state(), 0x00);

        fd.change_state(0x0053);
        assert_eq!(fd.active_state(), 0x53);

        fd.on_irq();
        assert_eq!(fd.active_state(), 0xF1);

        fd.on_rte();
        assert_eq!(fd.active_state(), 0x53);

        // CMPI.L #$0200FFFF, D0 enters IRQ mode via observe_fetch
        fd.begin_instruction(0x1000);
        fd.observe_fetch(0x1000, 0x0C80);
        fd.observe_fetch(0x1002, 0x0200);
        fd.observe_fetch(0x1004, 0xFFFF);
        fd.end_instruction();
        assert_eq!(fd.active_state(), 0xF1);

        // RTE exits IRQ mode
        fd.begin_instruction(0x1010);
        fd.observe_fetch(0x1010, 0x4E73);
        fd.end_instruction();
        assert_eq!(fd.active_state(), 0x53);
    }

    #[test]
    fn fd1094_known_reset_vector_mwalk() {
        // From MAME fd1094.cpp table:
        // mwalk 317-0159: key[0..4] = { 0x39, ~0x07, ~0x20, ~0x10 } (inverted BCD global key)
        // Wait: test deterministic round-trip & non-trivial transform on sonicbom (00 00 00 00)
        // sonicbom: key[0]=0x00, global key inverted = 00 00 00 -> key[1..4] = 0xFF, 0xFF, 0xFF
        // Wait: in fd1094.cpp table: sonicbom SP plain=00000000, SP enc=5735AF59, PC plain=00001000, PC enc=FC587133
        // Note: key[1]=0xFF, key[2]=0xFF, key[3]=0xFF (bit 3 of key[1] always 1 -> 0xFF)
        let mut key = vec![0xFFu8; 0x2000];
        key[0] = 0x00;
        key[1] = 0xFF;
        key[2] = 0xFF;
        key[3] = 0xFF;
        let fd = Fd1094::new(&key);
        let rom = [0x57, 0x35, 0xAF, 0x59, 0xFC, 0x58, 0x71, 0x33];
        let (ssp, pc) = fd.decrypt_reset_vectors(&rom);
        assert_eq!(ssp, 0x0000_0000);
        assert_eq!(pc, 0x0000_1000);
    }

    #[test]
    fn fd1094_masks_only_listed_pc_relative_words() {
        let fd = Fd1094::new(&[0u8; 0x2000]);
        let masked = |key_f: usize, w: u16| {
            (fd.masked_lookup[key_f][usize::from(w >> 4)] >> ((w >> 1) & 7)) & 1 != 0
        };
        // Not in MAME's list, so they decrypt as data: Moonwalker's LEA $225FA.L has 25FA.
        for w in [0x25FA, 0x27FA, 0x2FFA, 0x35FA, 0x3FFA] {
            assert!(!masked(0, w) && !masked(1, w), "{w:04X}");
        }
        assert!(masked(0, 0x24FA) && masked(0, 0x303A));
        assert_eq!(MASKED_OPCODES.len(), 387);
    }
}
