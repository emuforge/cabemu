//! Golden-age boards (Exidy, 8080, Universal, CVS, Atari 6502 and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod ambush;
mod astrof;
mod beezer;
mod blockade;
mod ccastles;
mod champbas;
mod cheekyms;
mod circus;
mod cosmic;
mod crbaloon;
mod cvs;
mod epos;
mod equites;
mod exidy;
mod killcom;
mod looping;
mod missile;
mod mmagic;
mod mouser;
mod n8080;
mod nitedrvr;
mod orca;
mod redalert;
mod sbrkout;
mod speedbal;
mod starfire;
mod sun;
mod suntv;
mod superbug;
mod taito8080;
mod tankbatt;
mod victory;

static DRIVERS: &[DriverFactory] = &[
    ambush::DRIVER,
    astrof::DRIVER,
    beezer::DRIVER,
    blockade::DRIVER,
    ccastles::DRIVER,
    champbas::DRIVER,
    cheekyms::DRIVER,
    circus::DRIVER,
    cosmic::DRIVER,
    crbaloon::DRIVER,
    cvs::DRIVER,
    epos::DRIVER,
    equites::DRIVER,
    exidy::DRIVER,
    killcom::DRIVER,
    looping::DRIVER,
    missile::DRIVER,
    mmagic::DRIVER,
    mouser::DRIVER,
    n8080::DRIVER,
    nitedrvr::DRIVER,
    orca::espial::DRIVER,
    orca::funkybee::DRIVER,
    orca::marineb::DRIVER,
    orca::vastar::DRIVER,
    orca::zodiack::DRIVER,
    redalert::DRIVER,
    sbrkout::DRIVER,
    speedbal::DRIVER,
    starfire::DRIVER,
    sun::arabian::DRIVER,
    sun::kangaroo::DRIVER,
    suntv::DRIVER,
    superbug::DRIVER,
    taito8080::DRIVER,
    tankbatt::DRIVER,
    victory::DRIVER,
];

/// This family's board drivers.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    DRIVERS
}

/// This family's ROM sets.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    [
        ambush::ROM_SETS,
        astrof::ROM_SETS,
        beezer::ROM_SETS,
        blockade::ROM_SETS,
        ccastles::ROM_SETS,
        champbas::ROM_SETS,
        cheekyms::ROM_SETS,
        circus::ROM_SETS,
        cosmic::ROM_SETS,
        crbaloon::ROM_SETS,
        cvs::ROM_SETS,
        epos::ROM_SETS,
        equites::ROM_SETS,
        exidy::ROM_SETS,
        killcom::ROM_SETS,
        looping::ROM_SETS,
        missile::ROM_SETS,
        mmagic::ROM_SETS,
        mouser::ROM_SETS,
        n8080::ROM_SETS,
        nitedrvr::ROM_SETS,
        orca::ROM_SETS,
        redalert::ROM_SETS,
        sbrkout::ROM_SETS,
        speedbal::ROM_SETS,
        starfire::ROM_SETS,
        sun::ROM_SETS,
        suntv::ROM_SETS,
        superbug::ROM_SETS,
        taito8080::ROM_SETS,
        tankbatt::ROM_SETS,
        victory::ROM_SETS,
    ]
    .concat()
}
