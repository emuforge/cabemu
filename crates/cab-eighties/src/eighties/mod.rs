//! 1980s Z80 and 6809 boards (Taito, Namco, Sanritsu, Alpha and others).

use cab_rom::RomSetDesc;

use crate::registry::DriverFactory;

mod buggychl;
mod chaknpop;
#[expect(dead_code, reason = "some parts are for boards that are not here yet")]
mod common;
mod exzisus;
mod flstory;
mod fortylove;
mod gladiatr;
mod gsword;
mod halleys;
mod jollyjgr;
mod kikikai;
mod lsasquad;
mod msisaac;
mod nycaptor;
mod pitnrun;
mod retofinv;
mod tceptor;
mod toypop;

#[cfg(test)]
mod tests;

static DRIVERS: &[DriverFactory] = &[
    buggychl::DRIVER,
    chaknpop::DRIVER,
    exzisus::DRIVER,
    flstory::DRIVER,
    fortylove::DRIVER,
    gladiatr::DRIVER,
    gsword::DRIVER,
    halleys::DRIVER,
    jollyjgr::DRIVER,
    kikikai::DRIVER,
    lsasquad::DRIVER,
    msisaac::DRIVER,
    nycaptor::DRIVER,
    pitnrun::DRIVER,
    retofinv::DRIVER,
    tceptor::DRIVER,
    toypop::DRIVER,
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
        buggychl::ROM_SETS,
        chaknpop::ROM_SETS,
        exzisus::ROM_SETS,
        flstory::ROM_SETS,
        fortylove::ROM_SETS,
        gladiatr::ROM_SETS,
        gsword::ROM_SETS,
        halleys::ROM_SETS,
        jollyjgr::ROM_SETS,
        kikikai::ROM_SETS,
        lsasquad::ROM_SETS,
        msisaac::ROM_SETS,
        nycaptor::ROM_SETS,
        pitnrun::ROM_SETS,
        retofinv::ROM_SETS,
        tceptor::ROM_SETS,
        toypop::ROM_SETS,
    ]
    .concat()
}
