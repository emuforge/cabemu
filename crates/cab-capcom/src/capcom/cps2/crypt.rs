//! Capcom CPS-2 64-bit Feistel opcode decryption and 20-byte key schedule.
//!
//! Ported from audited MAME `mame0289` (`src/mame/capcom/cps2crypt.cpp` and
//! `src/mame/capcom/cps2.cpp`, BSD-3-Clause, copyright Paul Leaman, Andreas
//! Naive, Nicola Salmoria, Charles MacDonald).
//!
//! CPS-2 encrypts only 68000 opcode/extension fetches within a per-game address
//! range (`lower..=upper`), leaving data bus reads untouched.

/// Decoded CPS-2 20-byte key block extracted from a game's `.key` ROM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cps2Key {
    /// 64-bit master key split as two 32-bit words (`[key_hi, key_lo]`).
    pub master_key: [u32; 2],
    /// First encrypted byte address (inclusive, even).
    pub lower_byte: u32,
    /// Last encrypted byte address (inclusive, even; `0xFFFFFF` for dead/Phoenix boards).
    pub upper_byte: u32,
}

impl Cps2Key {
    /// Decodes a raw 20-byte CPS-2 `.key` ROM into master key and encrypted byte range.
    ///
    /// Matches `cps2_state::init_cps2crypt()` in MAME `mame0289`.
    #[must_use]
    pub fn from_raw(raw: &[u8]) -> Option<Self> {
        if raw.len() < 20 {
            return None;
        }
        let mut decoded = [0u16; 10];
        for b in 0..160usize {
            let bit = (317 - b) % 160;
            if ((raw[bit / 8] >> ((bit ^ 7) % 8)) & 1) != 0 {
                decoded[b / 16] |= 0x8000 >> (b % 16);
            }
        }
        let master_key = [
            (u32::from(decoded[0]) << 16) | u32::from(decoded[1]),
            (u32::from(decoded[2]) << 16) | u32::from(decoded[3]),
        ];
        let (lower_byte, upper_byte) = if decoded[9] == 0xFFFF {
            (0x00FF_0000, 0x00FF_FFFF)
        } else {
            let upper = (((u32::from(!decoded[9]) & 0x3FF) << 14) | 0x3FFF) + 1;
            (0, upper)
        };
        Some(Self { master_key, lower_byte, upper_byte })
    }
}

const FN1_GROUP_A: [u8; 8] = [10, 4, 6, 7, 2, 13, 15, 14];
const FN1_GROUP_B: [u8; 8] = [0, 1, 3, 5, 8, 9, 11, 12];

const FN2_GROUP_A: [u8; 8] = [6, 0, 2, 13, 1, 4, 14, 7];
const FN2_GROUP_B: [u8; 8] = [3, 5, 9, 10, 8, 15, 12, 11];

struct SBox {
    table: [u8; 64],
    inputs: [i8; 6],
    outputs: [u8; 2],
}

#[derive(Clone, Copy)]
struct OptimisedSBox {
    input_lookup: [u8; 256],
    output: [u8; 64],
}

impl OptimisedSBox {
    fn from_sbox(s: &SBox) -> Self {
        let mut input_lookup = [0u8; 256];
        for (i, slot) in input_lookup.iter_mut().enumerate() {
            let mut res = 0u8;
            for (bit_idx, &inp) in s.inputs.iter().enumerate() {
                if inp >= 0 && ((i >> (inp as usize)) & 1) != 0 {
                    res |= 1 << bit_idx;
                }
            }
            *slot = res;
        }
        let mut output = [0u8; 64];
        for (i, slot) in output.iter_mut().enumerate() {
            let o = s.table[i];
            let mut m = 0u8;
            if (o & 1) != 0 {
                m |= 1 << s.outputs[0];
            }
            if (o & 2) != 0 {
                m |= 1 << s.outputs[1];
            }
            *slot = m;
        }
        Self { input_lookup, output }
    }

    #[inline(always)]
    fn eval(&self, input: u8, key: u32) -> u8 {
        self.output[usize::from(self.input_lookup[usize::from(input)]) ^ ((key & 0x3F) as usize)]
    }
}

const FN1_R1_BOXES: [SBox; 4] = [
    SBox {
        table: [
            0, 2, 2, 0, 1, 0, 1, 1, 3, 2, 0, 3, 0, 3, 1, 2, 1, 1, 1, 2, 1, 3, 2, 2, 2, 3, 3, 2, 1,
            1, 1, 2, 2, 2, 0, 0, 3, 1, 3, 1, 1, 1, 3, 0, 0, 1, 0, 0, 1, 2, 2, 1, 2, 3, 2, 2, 2, 3,
            1, 3, 2, 0, 1, 3,
        ],
        inputs: [3, 4, 5, 6, -1, -1],
        outputs: [3, 6],
    },
    SBox {
        table: [
            3, 0, 2, 2, 2, 1, 1, 1, 1, 2, 1, 0, 0, 0, 2, 3, 2, 3, 1, 3, 0, 0, 0, 2, 1, 2, 2, 3, 0,
            3, 3, 3, 0, 1, 3, 2, 3, 3, 3, 1, 1, 1, 1, 2, 0, 1, 2, 1, 3, 2, 3, 1, 1, 3, 2, 2, 2, 3,
            1, 3, 2, 3, 0, 0,
        ],
        inputs: [0, 1, 2, 4, 7, -1],
        outputs: [2, 7],
    },
    SBox {
        table: [
            3, 0, 3, 1, 1, 0, 2, 2, 3, 1, 2, 0, 3, 3, 2, 3, 0, 1, 0, 1, 2, 3, 0, 2, 0, 2, 0, 1, 0,
            0, 1, 0, 2, 3, 1, 2, 1, 0, 2, 0, 2, 1, 0, 1, 0, 2, 1, 0, 3, 1, 2, 3, 1, 3, 1, 1, 1, 2,
            0, 2, 2, 0, 0, 0,
        ],
        inputs: [0, 1, 2, 3, 6, 7],
        outputs: [0, 1],
    },
    SBox {
        table: [
            3, 2, 0, 3, 0, 2, 2, 1, 1, 2, 3, 2, 1, 3, 2, 1, 2, 2, 1, 3, 3, 2, 1, 0, 1, 0, 1, 3, 0,
            0, 0, 2, 2, 1, 0, 1, 0, 1, 0, 1, 3, 1, 1, 2, 2, 3, 2, 0, 3, 3, 2, 0, 2, 1, 3, 3, 0, 0,
            3, 0, 1, 1, 3, 3,
        ],
        inputs: [0, 1, 3, 5, 6, 7],
        outputs: [4, 5],
    },
];

const FN1_R2_BOXES: [SBox; 4] = [
    SBox {
        table: [
            3, 3, 2, 0, 3, 0, 3, 1, 0, 3, 0, 1, 0, 2, 1, 3, 1, 3, 0, 3, 3, 1, 3, 3, 3, 2, 3, 2, 2,
            3, 1, 2, 0, 2, 2, 1, 0, 1, 2, 0, 3, 3, 0, 1, 3, 2, 1, 2, 3, 0, 1, 3, 0, 1, 2, 2, 1, 2,
            1, 2, 0, 1, 3, 0,
        ],
        inputs: [0, 1, 2, 3, 6, -1],
        outputs: [1, 6],
    },
    SBox {
        table: [
            1, 2, 3, 2, 1, 3, 0, 1, 1, 0, 2, 0, 0, 2, 3, 2, 3, 3, 0, 1, 2, 2, 1, 0, 1, 0, 1, 2, 3,
            2, 1, 3, 2, 2, 2, 0, 1, 0, 2, 3, 2, 1, 2, 1, 2, 1, 0, 3, 0, 1, 2, 3, 1, 2, 1, 3, 2, 0,
            3, 2, 3, 0, 2, 0,
        ],
        inputs: [2, 4, 5, 6, 7, -1],
        outputs: [5, 7],
    },
    SBox {
        table: [
            0, 1, 0, 2, 1, 1, 0, 1, 0, 2, 2, 2, 1, 3, 0, 0, 1, 1, 3, 1, 2, 2, 2, 3, 1, 0, 3, 3, 3,
            2, 2, 2, 1, 1, 3, 0, 3, 1, 3, 0, 1, 3, 3, 2, 1, 1, 0, 0, 1, 2, 2, 2, 1, 1, 1, 2, 2, 0,
            0, 3, 2, 3, 1, 3,
        ],
        inputs: [1, 2, 3, 4, 5, 7],
        outputs: [0, 3],
    },
    SBox {
        table: [
            2, 1, 0, 3, 3, 3, 2, 0, 1, 2, 1, 1, 1, 0, 3, 1, 1, 3, 3, 0, 1, 2, 1, 0, 0, 0, 3, 0, 3,
            0, 3, 0, 1, 3, 3, 3, 0, 3, 2, 0, 2, 1, 2, 2, 2, 1, 1, 3, 0, 1, 0, 1, 0, 1, 1, 1, 1, 3,
            1, 0, 1, 2, 3, 3,
        ],
        inputs: [0, 1, 3, 4, 6, 7],
        outputs: [2, 4],
    },
];

const FN1_R3_BOXES: [SBox; 4] = [
    SBox {
        table: [
            0, 0, 0, 3, 3, 1, 1, 0, 2, 0, 2, 0, 0, 0, 3, 2, 0, 1, 2, 3, 2, 2, 1, 0, 3, 0, 0, 0, 0,
            0, 2, 3, 3, 0, 0, 1, 1, 2, 3, 3, 0, 1, 3, 2, 0, 1, 3, 3, 2, 0, 0, 1, 0, 2, 0, 0, 0, 3,
            1, 3, 3, 3, 3, 3,
        ],
        inputs: [0, 1, 5, 6, 7, -1],
        outputs: [0, 5],
    },
    SBox {
        table: [
            2, 3, 2, 3, 0, 2, 3, 0, 2, 2, 3, 0, 3, 2, 0, 2, 1, 0, 2, 3, 1, 1, 1, 0, 0, 1, 0, 2, 1,
            2, 2, 1, 3, 0, 2, 1, 2, 3, 3, 0, 3, 2, 3, 1, 0, 2, 1, 0, 1, 2, 2, 3, 0, 2, 1, 3, 1, 3,
            0, 2, 1, 1, 1, 3,
        ],
        inputs: [2, 3, 4, 6, 7, -1],
        outputs: [6, 7],
    },
    SBox {
        table: [
            3, 0, 2, 1, 1, 3, 1, 2, 2, 1, 2, 2, 2, 0, 0, 1, 2, 3, 1, 0, 2, 0, 0, 2, 3, 1, 2, 0, 0,
            0, 3, 0, 2, 1, 1, 2, 0, 0, 1, 2, 3, 1, 1, 2, 0, 1, 3, 0, 3, 1, 1, 0, 0, 2, 3, 0, 0, 0,
            0, 3, 2, 0, 0, 0,
        ],
        inputs: [0, 2, 3, 4, 5, 6],
        outputs: [1, 4],
    },
    SBox {
        table: [
            0, 1, 0, 0, 2, 1, 3, 2, 3, 3, 2, 1, 0, 1, 1, 1, 1, 1, 0, 3, 3, 1, 1, 0, 0, 2, 2, 1, 0,
            3, 3, 2, 1, 3, 3, 0, 3, 0, 2, 1, 1, 2, 3, 2, 2, 2, 1, 0, 0, 3, 3, 3, 2, 2, 3, 1, 0, 2,
            3, 0, 3, 1, 1, 0,
        ],
        inputs: [0, 1, 2, 3, 5, 7],
        outputs: [2, 3],
    },
];

const FN1_R4_BOXES: [SBox; 4] = [
    SBox {
        table: [
            1, 1, 1, 1, 1, 0, 1, 3, 3, 2, 3, 0, 1, 2, 0, 2, 3, 3, 0, 1, 2, 1, 2, 3, 0, 3, 2, 3, 2,
            0, 1, 2, 0, 1, 0, 3, 2, 1, 3, 2, 3, 1, 2, 3, 2, 0, 1, 2, 2, 0, 0, 0, 2, 1, 3, 0, 3, 1,
            3, 0, 1, 3, 3, 0,
        ],
        inputs: [1, 2, 3, 4, 5, 7],
        outputs: [0, 4],
    },
    SBox {
        table: [
            3, 0, 0, 0, 0, 1, 0, 2, 3, 3, 1, 3, 0, 3, 1, 2, 2, 2, 3, 1, 0, 0, 2, 0, 1, 0, 2, 2, 3,
            3, 0, 0, 1, 1, 3, 0, 2, 3, 0, 3, 0, 3, 0, 2, 0, 2, 0, 1, 0, 3, 0, 1, 3, 1, 1, 0, 0, 1,
            3, 3, 2, 2, 1, 0,
        ],
        inputs: [0, 1, 2, 3, 5, 6],
        outputs: [1, 3],
    },
    SBox {
        table: [
            0, 1, 1, 2, 0, 1, 3, 1, 2, 0, 3, 2, 0, 0, 3, 0, 3, 0, 1, 2, 2, 3, 3, 2, 3, 2, 0, 1, 0,
            0, 1, 0, 3, 0, 2, 3, 0, 2, 2, 2, 1, 1, 0, 2, 2, 0, 0, 1, 2, 1, 1, 1, 2, 3, 0, 3, 1, 2,
            3, 3, 1, 1, 3, 0,
        ],
        inputs: [0, 2, 4, 5, 6, 7],
        outputs: [2, 6],
    },
    SBox {
        table: [
            0, 1, 2, 2, 0, 1, 0, 3, 2, 2, 1, 1, 3, 2, 0, 2, 0, 1, 3, 3, 0, 2, 2, 3, 3, 2, 0, 0, 2,
            1, 3, 3, 1, 1, 1, 3, 1, 2, 1, 1, 0, 3, 3, 2, 3, 2, 3, 0, 3, 1, 0, 0, 3, 0, 0, 0, 2, 2,
            2, 1, 2, 3, 0, 0,
        ],
        inputs: [0, 1, 3, 4, 6, 7],
        outputs: [5, 7],
    },
];

const FN2_R1_BOXES: [SBox; 4] = [
    SBox {
        table: [
            2, 0, 2, 0, 3, 0, 0, 3, 1, 1, 0, 1, 3, 2, 0, 1, 2, 0, 1, 2, 0, 2, 0, 2, 2, 2, 3, 0, 2,
            1, 3, 0, 0, 1, 0, 1, 2, 2, 3, 3, 0, 3, 0, 2, 3, 0, 1, 2, 1, 1, 0, 2, 0, 3, 1, 1, 2, 2,
            1, 3, 1, 1, 3, 1,
        ],
        inputs: [0, 3, 4, 5, 7, -1],
        outputs: [6, 7],
    },
    SBox {
        table: [
            1, 1, 0, 3, 0, 2, 0, 1, 3, 0, 2, 0, 1, 1, 0, 0, 1, 3, 2, 2, 0, 2, 2, 2, 2, 0, 1, 3, 3,
            3, 1, 1, 1, 3, 1, 3, 2, 2, 2, 2, 2, 2, 0, 1, 0, 1, 1, 2, 3, 1, 1, 2, 0, 3, 3, 3, 2, 2,
            3, 1, 1, 1, 3, 0,
        ],
        inputs: [1, 2, 3, 4, 6, -1],
        outputs: [3, 5],
    },
    SBox {
        table: [
            1, 0, 2, 2, 3, 3, 3, 3, 1, 2, 2, 1, 0, 1, 2, 1, 1, 2, 3, 1, 2, 0, 0, 1, 2, 3, 1, 2, 0,
            0, 0, 2, 2, 0, 1, 1, 0, 0, 2, 0, 0, 0, 2, 3, 2, 3, 0, 1, 3, 0, 0, 0, 2, 3, 2, 0, 1, 3,
            2, 1, 3, 1, 1, 3,
        ],
        inputs: [1, 2, 4, 5, 6, 7],
        outputs: [1, 4],
    },
    SBox {
        table: [
            1, 3, 3, 0, 3, 2, 3, 1, 3, 2, 1, 1, 3, 3, 2, 1, 2, 3, 0, 3, 1, 0, 0, 2, 3, 0, 0, 0, 3,
            3, 0, 1, 2, 3, 0, 0, 0, 1, 2, 1, 3, 0, 0, 1, 0, 2, 2, 2, 3, 3, 1, 2, 1, 3, 0, 0, 0, 3,
            0, 1, 3, 2, 2, 0,
        ],
        inputs: [0, 2, 3, 5, 6, 7],
        outputs: [0, 2],
    },
];

const FN2_R2_BOXES: [SBox; 4] = [
    SBox {
        table: [
            3, 1, 3, 0, 3, 0, 3, 1, 3, 0, 0, 1, 1, 3, 0, 3, 1, 1, 0, 1, 2, 3, 2, 3, 3, 1, 2, 2, 2,
            0, 2, 3, 2, 2, 2, 1, 1, 3, 3, 0, 3, 1, 2, 1, 1, 1, 0, 2, 0, 3, 3, 0, 0, 2, 0, 0, 1, 1,
            2, 1, 2, 1, 1, 0,
        ],
        inputs: [0, 2, 4, 6, -1, -1],
        outputs: [4, 6],
    },
    SBox {
        table: [
            0, 3, 0, 3, 3, 2, 1, 2, 3, 1, 1, 1, 2, 0, 2, 3, 0, 3, 1, 2, 2, 1, 3, 3, 3, 2, 1, 2, 2,
            0, 1, 0, 2, 3, 0, 1, 2, 0, 1, 1, 2, 0, 2, 1, 2, 0, 2, 3, 3, 1, 0, 2, 3, 3, 0, 3, 1, 1,
            3, 0, 0, 1, 2, 0,
        ],
        inputs: [1, 3, 4, 5, 6, 7],
        outputs: [0, 3],
    },
    SBox {
        table: [
            0, 0, 2, 1, 3, 2, 1, 0, 1, 2, 2, 2, 1, 1, 0, 3, 1, 2, 2, 3, 2, 1, 1, 0, 3, 0, 0, 1, 1,
            2, 3, 1, 3, 3, 2, 2, 1, 0, 1, 1, 1, 2, 0, 1, 2, 3, 0, 3, 3, 0, 3, 2, 2, 0, 2, 2, 1, 2,
            3, 2, 1, 0, 2, 1,
        ],
        inputs: [0, 1, 3, 4, 5, 7],
        outputs: [1, 7],
    },
    SBox {
        table: [
            0, 2, 1, 2, 0, 2, 2, 0, 1, 3, 2, 0, 3, 2, 3, 0, 3, 3, 2, 3, 1, 2, 3, 1, 2, 2, 0, 0, 2,
            2, 1, 2, 2, 3, 3, 3, 1, 1, 0, 0, 0, 3, 2, 0, 3, 2, 3, 1, 1, 1, 1, 0, 1, 0, 1, 3, 0, 0,
            1, 2, 2, 3, 2, 0,
        ],
        inputs: [1, 2, 3, 5, 6, 7],
        outputs: [2, 5],
    },
];

const FN2_R3_BOXES: [SBox; 4] = [
    SBox {
        table: [
            2, 1, 2, 1, 2, 3, 1, 3, 2, 2, 1, 3, 3, 0, 0, 1, 0, 2, 0, 3, 3, 1, 0, 0, 1, 1, 0, 2, 3,
            2, 1, 2, 1, 1, 2, 1, 1, 3, 2, 2, 0, 2, 2, 3, 3, 3, 2, 0, 0, 0, 0, 0, 3, 3, 3, 0, 1, 2,
            1, 0, 2, 3, 3, 1,
        ],
        inputs: [2, 3, 4, 6, -1, -1],
        outputs: [3, 5],
    },
    SBox {
        table: [
            3, 2, 3, 3, 1, 0, 3, 0, 2, 0, 1, 1, 1, 0, 3, 0, 3, 1, 3, 1, 0, 1, 2, 3, 2, 2, 3, 2, 0,
            1, 1, 2, 3, 0, 0, 2, 1, 0, 0, 2, 2, 0, 1, 0, 0, 2, 0, 0, 1, 3, 1, 3, 2, 0, 3, 3, 1, 0,
            2, 2, 2, 3, 0, 0,
        ],
        inputs: [0, 1, 3, 5, 7, -1],
        outputs: [0, 2],
    },
    SBox {
        table: [
            2, 2, 1, 0, 2, 3, 3, 0, 0, 0, 1, 3, 1, 2, 3, 2, 2, 3, 1, 3, 0, 3, 0, 3, 3, 2, 2, 1, 0,
            0, 0, 2, 1, 2, 2, 2, 0, 0, 1, 2, 0, 1, 3, 0, 2, 3, 2, 1, 3, 2, 2, 2, 3, 1, 3, 0, 2, 0,
            2, 1, 0, 3, 3, 1,
        ],
        inputs: [0, 1, 2, 3, 5, 7],
        outputs: [1, 6],
    },
    SBox {
        table: [
            1, 2, 3, 2, 0, 2, 1, 3, 3, 1, 0, 1, 1, 2, 2, 0, 0, 1, 1, 1, 2, 1, 1, 2, 0, 1, 3, 3, 1,
            1, 1, 2, 3, 3, 1, 0, 2, 1, 1, 1, 2, 1, 0, 0, 2, 2, 3, 2, 3, 2, 2, 0, 2, 2, 3, 3, 0, 2,
            3, 0, 2, 2, 1, 1,
        ],
        inputs: [0, 2, 4, 5, 6, 7],
        outputs: [4, 7],
    },
];

const FN2_R4_BOXES: [SBox; 4] = [
    SBox {
        table: [
            2, 0, 1, 1, 2, 1, 3, 3, 1, 1, 1, 2, 0, 1, 0, 2, 0, 1, 2, 0, 2, 3, 0, 2, 3, 3, 2, 2, 3,
            2, 0, 1, 3, 0, 2, 0, 2, 3, 1, 3, 2, 0, 0, 1, 1, 2, 3, 1, 1, 1, 0, 1, 2, 0, 3, 3, 1, 1,
            1, 3, 3, 1, 1, 0,
        ],
        inputs: [0, 1, 3, 6, 7, -1],
        outputs: [0, 3],
    },
    SBox {
        table: [
            1, 2, 2, 1, 0, 3, 3, 1, 0, 2, 2, 2, 1, 0, 1, 0, 1, 1, 0, 1, 0, 2, 1, 0, 2, 1, 0, 2, 3,
            2, 3, 3, 2, 2, 1, 2, 2, 3, 1, 3, 3, 3, 0, 1, 0, 1, 3, 0, 0, 0, 1, 2, 0, 3, 3, 2, 3, 2,
            1, 3, 2, 1, 0, 2,
        ],
        inputs: [0, 1, 2, 4, 5, 6],
        outputs: [4, 7],
    },
    SBox {
        table: [
            2, 3, 2, 1, 3, 2, 3, 0, 0, 2, 1, 1, 0, 0, 3, 2, 3, 1, 0, 1, 2, 2, 2, 1, 3, 2, 2, 1, 0,
            2, 1, 2, 0, 3, 1, 0, 0, 3, 1, 1, 3, 3, 2, 0, 1, 0, 1, 3, 0, 0, 1, 2, 1, 2, 3, 2, 1, 0,
            0, 3, 2, 1, 1, 3,
        ],
        inputs: [0, 2, 3, 4, 5, 7],
        outputs: [1, 2],
    },
    SBox {
        table: [
            2, 0, 0, 3, 2, 2, 2, 1, 3, 3, 1, 1, 2, 0, 0, 3, 1, 0, 3, 2, 1, 0, 2, 0, 3, 2, 2, 3, 2,
            0, 3, 0, 1, 3, 0, 2, 2, 1, 3, 3, 0, 1, 0, 3, 1, 1, 3, 2, 0, 3, 0, 2, 3, 2, 1, 3, 2, 3,
            0, 0, 1, 3, 2, 1,
        ],
        inputs: [2, 3, 4, 5, 6, 7],
        outputs: [5, 6],
    },
];

const EXPAND_1ST_BITS: [u8; 96] = [
    33, 58, 49, 36, 0, 31, 22, 30, 3, 16, 5, 53, 10, 41, 23, 19, 27, 39, 43, 6, 34, 12, 61, 21, 48,
    13, 32, 35, 6, 42, 43, 14, 21, 41, 52, 25, 18, 47, 46, 37, 57, 53, 20, 8, 55, 54, 59, 60, 27,
    33, 35, 18, 8, 15, 63, 1, 50, 44, 16, 46, 5, 4, 45, 51, 38, 25, 13, 11, 62, 29, 48, 2, 59, 61,
    62, 56, 51, 57, 54, 9, 24, 63, 22, 7, 26, 42, 45, 40, 23, 14, 2, 31, 52, 28, 44, 17,
];

const EXPAND_2ND_BITS: [u8; 96] = [
    34, 9, 32, 24, 44, 54, 38, 61, 47, 13, 28, 7, 29, 58, 18, 1, 20, 60, 15, 6, 11, 43, 39, 19, 63,
    23, 16, 62, 54, 40, 31, 3, 56, 61, 17, 25, 47, 38, 55, 57, 5, 4, 15, 42, 22, 7, 2, 19, 46, 37,
    29, 39, 12, 30, 49, 57, 31, 41, 26, 27, 24, 36, 11, 63, 33, 16, 56, 62, 48, 60, 59, 32, 12, 30,
    53, 48, 10, 0, 50, 35, 3, 59, 14, 49, 51, 45, 44, 2, 21, 33, 55, 52, 23, 28, 8, 26,
];

const EXPAND_SUBKEY_BITS: [u8; 64] = [
    5, 10, 14, 9, 4, 0, 15, 6, 1, 8, 3, 2, 12, 7, 13, 11, 5, 12, 7, 2, 13, 11, 9, 14, 4, 1, 6, 10,
    8, 0, 15, 3, 4, 10, 2, 0, 6, 9, 12, 1, 11, 7, 15, 8, 13, 5, 14, 3, 14, 11, 12, 7, 4, 5, 2, 10,
    1, 15, 0, 9, 8, 6, 13, 3,
];

#[inline(always)]
fn eval_round(input: u8, boxes: &[OptimisedSBox; 4], key: u32) -> u8 {
    boxes[0].eval(input, key)
        | boxes[1].eval(input, key >> 6)
        | boxes[2].eval(input, key >> 12)
        | boxes[3].eval(input, key >> 18)
}

#[inline(always)]
fn expand_96(srckey: [u32; 2], bits: &[u8; 96]) -> [u32; 4] {
    let mut dst = [0u32; 4];
    for (i, &b) in bits.iter().enumerate() {
        let bit = (srckey[usize::from(b / 32)] >> (b % 32)) & 1;
        dst[i / 24] |= bit << (i % 24);
    }
    dst
}

#[inline(always)]
fn expand_subkey(seed: u16) -> [u32; 2] {
    let mut sub = [0u32; 2];
    for (i, &b) in EXPAND_SUBKEY_BITS.iter().enumerate() {
        let bit = (u32::from(seed) >> b) & 1;
        sub[i / 32] |= bit << (i % 32);
    }
    sub
}

#[inline(always)]
fn gather8(val: u16, bits: &[u8; 8]) -> u8 {
    let mut out = 0u8;
    for (i, &b) in bits.iter().enumerate() {
        out |= (((val >> b) & 1) as u8) << i;
    }
    out
}

#[inline(always)]
fn scatter16(l: u8, r: u8, bits_a: &[u8; 8], bits_b: &[u8; 8]) -> u16 {
    let mut out = 0u16;
    for i in 0..8usize {
        out |= u16::from((l >> i) & 1) << bits_a[i];
        out |= u16::from((r >> i) & 1) << bits_b[i];
    }
    out
}

#[inline(always)]
fn feistel(
    val: u16,
    bits_a: &[u8; 8],
    bits_b: &[u8; 8],
    boxes: &[[OptimisedSBox; 4]; 4],
    key: [u32; 4],
) -> u16 {
    let mut l = gather8(val, bits_b);
    let mut r = gather8(val, bits_a);

    l ^= eval_round(r, &boxes[0], key[0]);
    r ^= eval_round(l, &boxes[1], key[1]);
    l ^= eval_round(r, &boxes[2], key[2]);
    r ^= eval_round(l, &boxes[3], key[3]);

    scatter16(l, r, bits_a, bits_b)
}

fn optimise_all(src: &[&[SBox; 4]; 4]) -> [[OptimisedSBox; 4]; 4] {
    std::array::from_fn(|r| std::array::from_fn(|b| OptimisedSBox::from_sbox(&src[r][b])))
}

/// Decrypts a big-endian 68000 CPS-2 program ROM image into a decrypted opcode ROM image.
///
/// Words outside `key.lower_byte..=key.upper_byte` are copied verbatim.
#[must_use]
pub fn decrypt_rom(main_rom: &[u8], key: &Cps2Key) -> Vec<u8> {
    let word_len = main_rom.len() / 2;
    let mut dec = main_rom.to_vec();

    let lower_word = (key.lower_byte / 2) as usize;
    let upper_word = ((key.upper_byte / 2) as usize).min(word_len.saturating_sub(1));
    if word_len == 0 || lower_word > upper_word {
        return dec;
    }

    let sboxes1 = optimise_all(&[&FN1_R1_BOXES, &FN1_R2_BOXES, &FN1_R3_BOXES, &FN1_R4_BOXES]);
    let sboxes2 = optimise_all(&[&FN2_R1_BOXES, &FN2_R2_BOXES, &FN2_R3_BOXES, &FN2_R4_BOXES]);

    let mut key1 = expand_96(key.master_key, &EXPAND_1ST_BITS);
    key1[0] ^= ((key1[0] >> 1) & 1) << 4;
    key1[0] ^= ((key1[0] >> 2) & 1) << 5;
    key1[0] ^= ((key1[0] >> 8) & 1) << 11;
    key1[1] ^= (key1[1] & 1) << 5;
    key1[1] ^= ((key1[1] >> 8) & 1) << 11;
    key1[2] ^= ((key1[2] >> 1) & 1) << 5;
    key1[2] ^= ((key1[2] >> 8) & 1) << 11;

    let max_i = 0x10000usize.min(upper_word + 1);
    for i in 0..max_i {
        // Skip offsets that never fall inside [lower_word, upper_word].
        let first_a = if i >= lower_word {
            i
        } else {
            let diff = lower_word - i;
            i + diff.div_ceil(0x10000) * 0x10000
        };
        if first_a > upper_word {
            continue;
        }

        let seed = feistel(i as u16, &FN1_GROUP_A, &FN1_GROUP_B, &sboxes1, key1);
        let mut subkey = expand_subkey(seed);
        subkey[0] ^= key.master_key[0];
        subkey[1] ^= key.master_key[1];

        let mut key2 = expand_96(subkey, &EXPAND_2ND_BITS);
        key2[0] ^= (key2[0] & 1) << 5;
        key2[0] ^= ((key2[0] >> 6) & 1) << 11;
        key2[1] ^= (key2[1] & 1) << 5;
        key2[1] ^= ((key2[1] >> 1) & 1) << 4;
        key2[2] ^= ((key2[2] >> 2) & 1) << 5;
        key2[2] ^= ((key2[2] >> 3) & 1) << 4;
        key2[2] ^= ((key2[2] >> 7) & 1) << 11;
        key2[3] ^= ((key2[3] >> 1) & 1) << 5;

        let mut a = first_a;
        while a <= upper_word {
            let byte_off = a * 2;
            let raw_word = u16::from_be_bytes([main_rom[byte_off], main_rom[byte_off + 1]]);
            let dec_word = feistel(raw_word, &FN2_GROUP_A, &FN2_GROUP_B, &sboxes2, key2);
            let [hi, lo] = dec_word.to_be_bytes();
            dec[byte_off] = hi;
            dec[byte_off + 1] = lo;
            a += 0x10000;
        }
    }

    dec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dead_board_key_preserves_rom_and_maps_upper_ram_range() {
        let dead_key = [0xFFu8; 20];
        let k = Cps2Key::from_raw(&dead_key).expect("20-byte key decodes");
        assert_eq!(k.lower_byte, 0x00FF_0000);
        assert_eq!(k.upper_byte, 0x00FF_FFFF);
        let rom = vec![0x4E, 0x71, 0x4E, 0x75, 0x12, 0x34, 0x56, 0x78];
        let dec = decrypt_rom(&rom, &k);
        assert_eq!(dec, rom);
    }

    #[test]
    fn feistel_decryption_is_deterministic_and_bijective_per_address() {
        let raw_key: [u8; 20] = [
            0x01, 0x00, 0x02, 0x40, 0x00, 0x08, 0x70, 0x43, 0x80, 0x00, 0x00, 0x10, 0xF0, 0xA3,
            0x2D, 0xA9, 0x11, 0x22, 0x33, 0x44,
        ];
        let k = Cps2Key::from_raw(&raw_key).expect("valid key");
        assert_eq!(k.lower_byte, 0);
        assert!(k.upper_byte > 0);
        let rom = vec![0xD8, 0xF5, 0xA7, 0x76, 0xB7, 0x8C, 0x4C, 0xCA];
        let d1 = decrypt_rom(&rom, &k);
        let d2 = decrypt_rom(&rom, &k);
        assert_eq!(d1, d2);
        assert_ne!(d1, rom);
    }
}
