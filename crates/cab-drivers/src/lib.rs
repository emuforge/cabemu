//! Modular 2D arcade board driver trait, shared input/configuration types,
//! and static driver registry.
//!
//! Each arcade hardware family (Golden Age, Capcom CPS-1, SNK Neo Geo MVS, etc.) is a crate of
//! its own, implementing [`ArcadeDriver`]; [`registry`] lists them all.
#![forbid(unsafe_code)]

pub use cab_atari::atari;
pub use cab_atari_vector::atari_vector;
pub use cab_board::*;
pub use cab_capcom::capcom;
pub use cab_classic::classic;
pub use cab_classic_ext::classic_ext;
pub use cab_cps1::cps1;
pub use cab_cv1k::cv1k;
pub use cab_dataeast::dataeast;
pub use cab_deco32::deco32;
pub use cab_early80s::early80s;
pub use cab_eighties::eighties;
pub use cab_gaelco::gaelco;
pub use cab_golden::golden;
pub use cab_golden2::golden2;
pub use cab_igs::igs;
pub use cab_irem_seibu::irem_seibu;
pub use cab_konami::konami;
pub use cab_m68020::m68020_arcade;
pub use cab_metro::metro;
pub use cab_mid80s::mid80s;
pub use cab_mid90s::mid90s;
pub use cab_midway::midway;
pub use cab_namco_snk::namco_snk;
pub use cab_namco32::namco32;
pub use cab_neogeo::neogeo;
pub use cab_nineties::nineties;
pub use cab_racers::racers;
pub use cab_sega16::sega16;
pub use cab_sh2::sh2_arcade;
pub use cab_shmup16::shmup16;
pub use cab_spi::spi;
pub use cab_taito::taito;
pub use cab_v60::v60_arcade;
pub use cab_vector::vector;

mod mame_listed;
pub mod registry;
