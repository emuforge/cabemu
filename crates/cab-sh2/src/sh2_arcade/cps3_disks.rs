//! The CD of each CPS-3 CD set, as MAME's `capcom/cps3.cpp` lists it (`DISK_REGION("cdrom")`,
//! `DISK_IMAGE_READONLY`). The board's CD-ROM drive is the region `"cdrom"`.
//!
//! The disks are optional while the CPS-3 board does not read its CD: a set loads without one.

use cab_rom::{DiskDesc, DiskFlags, SetDisks};

/// A CPS-3 CD that the game only reads.
const CD: DiskFlags = DiskFlags::READONLY.with(DiskFlags::OPTIONAL);

macro_rules! cd {
    ($set:literal, $name:literal, $sha1:literal) => {
        SetDisks {
            shortname: $set,
            disks: &[DiskDesc { region: "cdrom", name: $name, sha1: $sha1, flags: CD }],
        }
    };
}

/// Every CPS-3 set's CD.
pub static DISK_SETS: &[SetDisks] = &[
    cd!("redearth", "cap-wzd-5", "034c375c3f2f68723eef530b40da909a7be7b556"),
    cd!("redearthr1", "cap-wzd-3", "a6ff67093db6bc80ee5fc46e4300e0177b213a52"),
    cd!("warzard", "cap-wzd-5", "034c375c3f2f68723eef530b40da909a7be7b556"),
    cd!("warzardr1", "cap-wzd-3", "a6ff67093db6bc80ee5fc46e4300e0177b213a52"),
    cd!("sfiii", "cap-sf3-3", "20aa46f8ffeb235205dc95cfd8fba42c7d102355"),
    cd!("sfiiiu", "cap-sf3-3", "20aa46f8ffeb235205dc95cfd8fba42c7d102355"),
    cd!("sfiiia", "cap-sf3-3", "20aa46f8ffeb235205dc95cfd8fba42c7d102355"),
    cd!("sfiiij", "cap-sf3-3", "20aa46f8ffeb235205dc95cfd8fba42c7d102355"),
    cd!("sfiiih", "cap-sf3-3", "20aa46f8ffeb235205dc95cfd8fba42c7d102355"),
    cd!("sfiii2", "cap-3ga000", "a0c11a5c3057dc1ad3962aa38adf95acb3430bec"),
    cd!("sfiii2a", "cap-3ga000", "a0c11a5c3057dc1ad3962aa38adf95acb3430bec"),
    cd!("sfiii2j", "cap-3ga000", "a0c11a5c3057dc1ad3962aa38adf95acb3430bec"),
    cd!("sfiii2h", "cap-3ga000", "a0c11a5c3057dc1ad3962aa38adf95acb3430bec"),
    cd!("jojo", "cap-jjk-3", "dc6e74b5e02e13f62cb8c4e234dd6061501e49c1"),
    cd!("jojor1", "cap-jjk-2", "ce22d10f2b35a0e00f8d83642b97842c9b2327fa"),
    cd!("jojor2", "cap-jjk000", "a24e174aaaf47f98312a38129645026a613cd344"),
    cd!("jojou", "cap-jjk-3", "dc6e74b5e02e13f62cb8c4e234dd6061501e49c1"),
    cd!("jojour1", "cap-jjk-2", "ce22d10f2b35a0e00f8d83642b97842c9b2327fa"),
    cd!("jojour2", "cap-jjk000", "a24e174aaaf47f98312a38129645026a613cd344"),
    cd!("jojoj", "cap-jjk-3", "dc6e74b5e02e13f62cb8c4e234dd6061501e49c1"),
    cd!("jojojr1", "cap-jjk-2", "ce22d10f2b35a0e00f8d83642b97842c9b2327fa"),
    cd!("jojojr2", "cap-jjk000", "a24e174aaaf47f98312a38129645026a613cd344"),
    cd!("jojoa", "cap-jjk-3", "dc6e74b5e02e13f62cb8c4e234dd6061501e49c1"),
    cd!("jojoar1", "cap-jjk-2", "ce22d10f2b35a0e00f8d83642b97842c9b2327fa"),
    cd!("jojoar2", "cap-jjk000", "a24e174aaaf47f98312a38129645026a613cd344"),
    cd!("sfiii3", "cap-33s-2", "5a090956fc6d68e496ac42854199059898f2fe16"),
    cd!("sfiii3r1", "cap-33s-1", "92e146fea751404077919da91f4c5112742627ed"),
    cd!("sfiii3u", "cap-33s-2", "5a090956fc6d68e496ac42854199059898f2fe16"),
    cd!("sfiii3ur1", "cap-33s-1", "92e146fea751404077919da91f4c5112742627ed"),
    cd!("sfiii3j", "cap-33s-2", "5a090956fc6d68e496ac42854199059898f2fe16"),
    cd!("sfiii3jr1", "cap-33s-1", "92e146fea751404077919da91f4c5112742627ed"),
    cd!("jojobar1", "cap-jjm-1", "8628d3fa555fbd5f4121082e925c1834b76c5e65"),
    cd!("jojobajr1", "cap-jjm-1", "8628d3fa555fbd5f4121082e925c1834b76c5e65"),
    cd!("jojobar2", "cap-jjm-0", "1651896d127dbf32af99175ae91227cd90675aaa"),
    cd!("jojobajr2", "cap-jjm-0", "1651896d127dbf32af99175ae91227cd90675aaa"),
    cd!("cps3boot", "unicd-cps3_for_standard_sh2_v4", "099c52bd38753f0f4876243e7aa87ca482a2dcb7"),
    cd!(
        "cps3booto",
        "no-battery_multi-game_bootleg_cd_for_hd6417095_sh2",
        "6057cc3ec7991c0c00a7ab9da6ac2f92c9fb1aed"
    ),
    cd!(
        "cps3booto2",
        "no-battery_multi-game_bootleg_cd_for_hd6417095_sh2_older",
        "123f2fcb0f3dd3d6b859e82a51d0127e46763776"
    ),
    cd!(
        "cps3bs32",
        "sfiii_2nd_impact_converted_for_standard_sh2_v3",
        "8f180d159e88042a1e819cefd39eef67f5e86e3d"
    ),
    cd!(
        "cps3bs32a",
        "sfiii_2nd_impact_converted_for_standard_sh2_older",
        "8a8e4138c3bf12435933ab9d9ace510513200843"
    ),
    cd!("cps3boota", "unicd-cps3_for_custom_sh2_v5", "50a5b2845d3dd3de3bce15c4f1b58500db80cabe"),
    cd!(
        "cps3bootao",
        "no-battery_multi-game_bootleg_cd_for_dead_security_cart",
        "1ede2f1ba197ee787208358a13eae7185a5ae3b2"
    ),
    cd!(
        "cps3bootao2",
        "no-battery_multi-game_bootleg_cd_for_dead_security_cart_older",
        "4b0b673b45dac94da018576c0a7f8644653fc564"
    ),
];
