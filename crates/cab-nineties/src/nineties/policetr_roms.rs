//! ROM sets, from MAME 0.289's `src/mame/misc/policetr.cpp`.

use cab_rom::RomSetDesc;

use super::policetr::DRIVER_ID;
use cab_gaelco::romset;

romset! { POLICETR, "policetr", None, "Police Trainer (Rev 1.3B, Rev 0.3 PCB)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_police_trainer_p-p_marketing.u121", 0x100000, 0x56b0b00a, 0x0, SKIP_1]
        ["u120_police_trainer_p-p_marketing.u120", 0x100000, 0xca664142, 0x1, SKIP_1]
        ["u125_police_trainer_p-p_marketing.u125", 0x100000, 0xe9ccf3a0, 0x200000, SKIP_1]
        ["u124_police_trainer_p-p_marketing.u124", 0x100000, 0xf4acf921, 0x200001, SKIP_1]
    ];
    "maincpu", 0x80000, 0x00, [
        ["u113_no_hi_a589.u113", 0x20000, 0x4bfb0fb5, 0x0, SKIP_3]
        ["u112_no_hi_36da.u112", 0x20000, 0x505a89bf, 0x1, SKIP_3]
        ["u111_no_hi_e6e6.u111", 0x20000, 0x68e5936e, 0x2, SKIP_3]
        ["u110_no_hi_9f17.u110", 0x20000, 0x0392824d, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_police_trainer_p-p_marketing.u160", 0x100000, 0xf267f813, 0x0, NONE]
        ["u162_police_trainer_p-p_marketing.u162", 0x100000, 0x75fe850e, 0x100000, NONE]
    ];
} }

romset! { POLICETR13, "policetr13", Some("policetr"), "Police Trainer (Rev 1.3)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_police_trainer_p-p_marketing.u121", 0x100000, 0x56b0b00a, 0x0, SKIP_1]
        ["u120_police_trainer_p-p_marketing.u120", 0x100000, 0xca664142, 0x1, SKIP_1]
        ["u125_police_trainer_p-p_marketing.u125", 0x100000, 0xe9ccf3a0, 0x200000, SKIP_1]
        ["u124_police_trainer_p-p_marketing.u124", 0x100000, 0xf4acf921, 0x200001, SKIP_1]
    ];
    "maincpu", 0x80000, 0x00, [
        ["1.3_4-1-97_u113_a707.u113", 0x20000, 0x7b34d366, 0x0, SKIP_3]
        ["1.3_4-1-97_u112_381c.u112", 0x20000, 0x57d059c8, 0x1, SKIP_3]
        ["1.3_4-1-97_u111_e96e.u111", 0x20000, 0xfb5ce933, 0x2, SKIP_3]
        ["1.3_4-1-97_u110_a2fd.u110", 0x20000, 0x40bd6f60, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_police_trainer_p-p_marketing.u160", 0x100000, 0xf267f813, 0x0, NONE]
        ["u162_police_trainer_p-p_marketing.u162", 0x100000, 0x75fe850e, 0x100000, NONE]
    ];
} }

romset! { POLICETR11, "policetr11", Some("policetr"), "Police Trainer (Rev 1.1)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_police_trainer_p-p_marketing.u121", 0x100000, 0x56b0b00a, 0x0, SKIP_1]
        ["u120_police_trainer_p-p_marketing.u120", 0x100000, 0xca664142, 0x1, SKIP_1]
        ["u125_police_trainer_p-p_marketing.u125", 0x100000, 0xe9ccf3a0, 0x200000, SKIP_1]
        ["u124_police_trainer_p-p_marketing.u124", 0x100000, 0xf4acf921, 0x200001, SKIP_1]
    ];
    "maincpu", 0x80000, 0x00, [
        ["1.1_1-6-97_u113_87a7.u113", 0x20000, 0x3d62f6d6, 0x0, SKIP_3]
        ["1.1_1-6-97_u112_9bdb.u112", 0x20000, 0x942b280b, 0x1, SKIP_3]
        ["1.1_1-6-97_u111_7aa2.u111", 0x20000, 0xda6c45a7, 0x2, SKIP_3]
        ["1.1_1-6-97_u110_ac17.u110", 0x20000, 0xf1c8a8c0, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_police_trainer_p-p_marketing.u160", 0x100000, 0xf267f813, 0x0, NONE]
        ["u162_police_trainer_p-p_marketing.u162", 0x100000, 0x75fe850e, 0x100000, NONE]
    ];
} }

romset! { POLICETR10, "policetr10", Some("policetr"), "Police Trainer (Rev 1.0)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_10-7-96.u121", 0x80000, 0x9d31e805, 0x0, SKIP_1]
        ["u120_10-7-96.u120", 0x80000, 0xb03b9d46, 0x1, SKIP_1]
        ["u123_10-7-96.u123", 0x80000, 0x80557cf1, 0x100000, SKIP_1]
        ["u122_10-7-96.u122", 0x80000, 0xeca09f41, 0x100001, SKIP_1]
        ["u125_10-7-96.u125", 0x80000, 0x24bddc51, 0x200000, SKIP_1]
        ["u124_10-7-96.u124", 0x80000, 0xf1a43dee, 0x200001, SKIP_1]
        ["u127_10-7-96.u127", 0x80000, 0x5031ea1e, 0x300000, SKIP_1]
        ["u126_10-7-96.u126", 0x80000, 0x33bf2653, 0x300001, SKIP_1]
    ];
    "maincpu", 0x80000, 0x00, [
        ["u113_10-7-96.u113", 0x20000, 0x3e27a0ce, 0x0, SKIP_3]
        ["u112_10-7-96.u112", 0x20000, 0xfcbcf4ca, 0x1, SKIP_3]
        ["u111_10-7-96.u111", 0x20000, 0x61f79667, 0x2, SKIP_3]
        ["u110_10-7-96.u110", 0x20000, 0x5c3c1548, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_10-7-96.u160", 0x80000, 0xcd374405, 0x0, NONE]
        ["u161_10-7-96.u161", 0x80000, 0xc33e3497, 0x80000, NONE]
        ["u162_10-7-96.u162", 0x80000, 0xe7e02312, 0x100000, NONE]
        ["u163_10-7-96.u163", 0x80000, 0x1053b94a, 0x180000, NONE]
    ];
} }

romset! { POLICETR13A, "policetr13a", Some("policetr"), "Police Trainer (Rev 1.3B Newer, Rev 0.5B PCB)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_police_trainer_p-p_marketing.u121", 0x100000, 0x56b0b00a, 0x0, SKIP_1]
        ["u120_police_trainer_p-p_marketing.u120", 0x100000, 0xca664142, 0x1, SKIP_1]
        ["u125_police_trainer_p-p_marketing.u125", 0x100000, 0xe9ccf3a0, 0x200000, SKIP_1]
        ["u124_police_trainer_p-p_marketing.u124", 0x100000, 0xf4acf921, 0x200001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["police_trainer_av1.3_u113_fb46.u113", 0x40000, 0x909c052d, 0x0, SKIP_3]
        ["police_trainer_av1.3_u112_201d.u112", 0x40000, 0xf9dc9ca8, 0x1, SKIP_3]
        ["police_trainer_av1.3_u111_f343.u111", 0x40000, 0x8c4f3a64, 0x2, SKIP_3]
        ["police_trainer_av1.3_u110_050c.u110", 0x40000, 0x738a8277, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_police_trainer_p-p_marketing.u160", 0x100000, 0xf267f813, 0x0, NONE]
        ["u162_police_trainer_p-p_marketing.u162", 0x100000, 0x75fe850e, 0x100000, NONE]
    ];
} }

romset! { POLICETR13B, "policetr13b", Some("policetr"), "Police Trainer (Rev 1.3B, Rev 0.5B PCB)", "1996", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x400000, 0x00, [
        ["u121_police_trainer_p-p_marketing.u121", 0x100000, 0x56b0b00a, 0x0, SKIP_1]
        ["u120_police_trainer_p-p_marketing.u120", 0x100000, 0xca664142, 0x1, SKIP_1]
        ["u125_police_trainer_p-p_marketing.u125", 0x100000, 0xe9ccf3a0, 0x200000, SKIP_1]
        ["u124_police_trainer_p-p_marketing.u124", 0x100000, 0xf4acf921, 0x200001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["police_trainer_v1.3b_u113_cb73.u113", 0x20000, 0xd636c00d, 0x0, SKIP_3]
        ["police_trainer_v1.3b_u112_974c.u112", 0x20000, 0x86f0497e, 0x1, SKIP_3]
        ["police_trainer_v1.3b_u111_e5f1.u111", 0x20000, 0x39e96d6a, 0x2, SKIP_3]
        ["police_trainer_v1.3b_u110_556d.u110", 0x20000, 0xd7e6f4cb, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_police_trainer_p-p_marketing.u160", 0x100000, 0xf267f813, 0x0, NONE]
        ["u162_police_trainer_p-p_marketing.u162", 0x100000, 0x75fe850e, 0x100000, NONE]
    ];
} }

romset! { SSHOOTER, "sshooter", None, "Sharpshooter (Rev 1.9)", "1998", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x800000, 0x00, [
        ["u121_1-1_g10_021998_ecie-9418_sharpshooter.u121", 0x100000, 0x22e27dd6, 0x0, SKIP_1]
        ["u120_1-2_g10_021998_ecie-3395_sharpshooter.u120", 0x100000, 0x30173b1b, 0x1, SKIP_1]
        ["u125_2-1_g10_021998_ecie-4584_sharpshooter.u125", 0x100000, 0x79e8520a, 0x200000, SKIP_1]
        ["u124_2-2_g10_021998_ecie-c816_sharpshooter.u124", 0x100000, 0x8e805970, 0x200001, SKIP_1]
        ["u123_3-1_g10_021998_ecie-4167_sharpshooter.u123", 0x100000, 0xd045bb62, 0x400000, SKIP_1]
        ["u122_3-2_g10_021998_ecie-70fc_sharpshooter.u122", 0x100000, 0x163cc133, 0x400001, SKIP_1]
        ["u127_4-1_g10_021998_ecie-da65_sharpshooter.u127", 0x100000, 0x76a7a591, 0x600000, SKIP_1]
        ["u126_4-2_g10_021998_ecie-7bdf_sharpshooter.u126", 0x100000, 0xab1b9d60, 0x600001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["sharpshooter_v1.9_u113_664a.u113", 0x40000, 0xde536a90, 0x0, SKIP_3]
        ["sharpshooter_v1.9_u112_9dae.u112", 0x40000, 0x2e4e1837, 0x1, SKIP_3]
        ["sharpshooter_v1.9_u111_c3b6.u111", 0x40000, 0x485d03e8, 0x2, SKIP_3]
        ["sharpshooter_v1.9_u110_9b6b.u110", 0x40000, 0xdf6a0a45, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_1-1_s12_030398_ecie-4791.u160", 0x100000, 0x1c603d42, 0x0, NONE]
        ["u162_2-1_s12_030398_ecie-d722.u162", 0x100000, 0x40ef448a, 0x100000, NONE]
    ];
} }

romset! { SSHOOTER17, "sshooter17", Some("sshooter"), "Sharpshooter (Rev 1.7)", "1998", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x800000, 0x00, [
        ["u121_1-1_g10_021998_ecie-9418_sharpshooter.u121", 0x100000, 0x22e27dd6, 0x0, SKIP_1]
        ["u120_1-2_g10_021998_ecie-3395_sharpshooter.u120", 0x100000, 0x30173b1b, 0x1, SKIP_1]
        ["u125_2-1_g10_021998_ecie-4584_sharpshooter.u125", 0x100000, 0x79e8520a, 0x200000, SKIP_1]
        ["u124_2-2_g10_021998_ecie-c816_sharpshooter.u124", 0x100000, 0x8e805970, 0x200001, SKIP_1]
        ["u123_3-1_g10_021998_ecie-4167_sharpshooter.u123", 0x100000, 0xd045bb62, 0x400000, SKIP_1]
        ["u122_3-2_g10_021998_ecie-70fc_sharpshooter.u122", 0x100000, 0x163cc133, 0x400001, SKIP_1]
        ["u127_4-1_g10_021998_ecie-da65_sharpshooter.u127", 0x100000, 0x76a7a591, 0x600000, SKIP_1]
        ["u126_4-2_g10_021998_ecie-7bdf_sharpshooter.u126", 0x100000, 0xab1b9d60, 0x600001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["sharpshooter_v1.7_u113_32ad.u113", 0x40000, 0xa8c96af5, 0x0, SKIP_3]
        ["sharpshooter_v1.7_u112_511d.u112", 0x40000, 0xc732d5fa, 0x1, SKIP_3]
        ["sharpshooter_v1.7_u111_a569.u111", 0x40000, 0x4240fa2f, 0x2, SKIP_3]
        ["sharpshooter_v1.7_u110_a30c.u110", 0x40000, 0x8ae744ce, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_1-1_s12_030398_ecie-4791.u160", 0x100000, 0x1c603d42, 0x0, NONE]
        ["u162_2-1_s12_030398_ecie-d722.u162", 0x100000, 0x40ef448a, 0x100000, NONE]
    ];
} }

romset! { SSHOOTER12, "sshooter12", Some("sshooter"), "Sharpshooter (Rev 1.2)", "1998", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x800000, 0x00, [
        ["u121_1-1_g10_021998_ecie-9418_sharpshooter.u121", 0x100000, 0x22e27dd6, 0x0, SKIP_1]
        ["u120_1-2_g10_021998_ecie-3395_sharpshooter.u120", 0x100000, 0x30173b1b, 0x1, SKIP_1]
        ["u125_2-1_g10_021998_ecie-4584_sharpshooter.u125", 0x100000, 0x79e8520a, 0x200000, SKIP_1]
        ["u124_2-2_g10_021998_ecie-c816_sharpshooter.u124", 0x100000, 0x8e805970, 0x200001, SKIP_1]
        ["u123_3-1_g10_021998_ecie-4167_sharpshooter.u123", 0x100000, 0xd045bb62, 0x400000, SKIP_1]
        ["u122_3-2_g10_021998_ecie-70fc_sharpshooter.u122", 0x100000, 0x163cc133, 0x400001, SKIP_1]
        ["u127_4-1_g10_021998_ecie-da65_sharpshooter.u127", 0x100000, 0x76a7a591, 0x600000, SKIP_1]
        ["u126_4-2_g10_021998_ecie-7bdf_sharpshooter.u126", 0x100000, 0xab1b9d60, 0x600001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["u113_1-1_c121012_041798_9c16-3c05_sharpshooter.u113", 0x40000, 0x73dbaf4b, 0x0, SKIP_3]
        ["u112_1-2_c121012_041798_9c16-e3bf_sharpshooter.u112", 0x40000, 0x06fbc2de, 0x1, SKIP_3]
        ["u111_1-3_c121012_041798_9c16-d0a1_sharpshooter.u111", 0x40000, 0x0b291731, 0x2, SKIP_3]
        ["u110_1-4_c121012_041798_9c16-abb1_sharpshooter.u110", 0x40000, 0x76841008, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_1-1_s12_030398_ecie-4791.u160", 0x100000, 0x1c603d42, 0x0, NONE]
        ["u162_2-1_s12_030398_ecie-d722.u162", 0x100000, 0x40ef448a, 0x100000, NONE]
    ];
} }

romset! { SSHOOTER11, "sshooter11", Some("sshooter"), "Sharpshooter (Rev 1.1)", "1998", "P&P Marketing", DRIVER_ID, [394, 240, 60.0, Horizontal], 2, 1, true, false, {
    "gfx", 0x800000, 0x00, [
        ["u121_1-1_g10_021998_ecie-9418_sharpshooter.u121", 0x100000, 0x22e27dd6, 0x0, SKIP_1]
        ["u120_1-2_g10_021998_ecie-3395_sharpshooter.u120", 0x100000, 0x30173b1b, 0x1, SKIP_1]
        ["u125_2-1_g10_021998_ecie-4584_sharpshooter.u125", 0x100000, 0x79e8520a, 0x200000, SKIP_1]
        ["u124_2-2_g10_021998_ecie-c816_sharpshooter.u124", 0x100000, 0x8e805970, 0x200001, SKIP_1]
        ["u123_3-1_g10_021998_ecie-4167_sharpshooter.u123", 0x100000, 0xd045bb62, 0x400000, SKIP_1]
        ["u122_3-2_g10_021998_ecie-70fc_sharpshooter.u122", 0x100000, 0x163cc133, 0x400001, SKIP_1]
        ["u127_4-1_g10_021998_ecie-da65_sharpshooter.u127", 0x100000, 0x76a7a591, 0x600000, SKIP_1]
        ["u126_4-2_g10_021998_ecie-7bdf_sharpshooter.u126", 0x100000, 0xab1b9d60, 0x600001, SKIP_1]
    ];
    "maincpu", 0x100000, 0x00, [
        ["u113_1-1_c111012_040398_9c16-b347_sharpshooter.u113", 0x40000, 0xc19693f3, 0x0, SKIP_3]
        ["u112_1-2_c111012_040398_9c16-502a_sharpshooter.u112", 0x40000, 0xa5ab6d82, 0x1, SKIP_3]
        ["u111_1-3_c111012_040398_9c16-239d_sharpshooter.u111", 0x40000, 0xec209b5f, 0x2, SKIP_3]
        ["u110_1-4_c111012_040398_9c16-80c3_sharpshooter.u110", 0x40000, 0x0f1de201, 0x3, SKIP_3]
    ];
    "bsmt", 0x1000000, 0x00, [
        ["u160_1-1_s12_030398_ecie-4791.u160", 0x100000, 0x1c603d42, 0x0, NONE]
        ["u162_2-1_s12_030398_ecie-d722.u162", 0x100000, 0x40ef448a, 0x100000, NONE]
    ];
} }

/// Every set here.
pub static ROM_SETS: &[&RomSetDesc] = &[
    &POLICETR,
    &POLICETR13,
    &POLICETR11,
    &POLICETR10,
    &POLICETR13A,
    &POLICETR13B,
    &SSHOOTER,
    &SSHOOTER17,
    &SSHOOTER12,
    &SSHOOTER11,
];
