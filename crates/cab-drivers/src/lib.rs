//! Modular 2D arcade board driver trait, shared input/configuration types,
//! and static driver registry.
//!
//! Each arcade hardware family (Golden Age, Capcom CPS-1, SNK Neo Geo MVS, etc.) is a crate of
//! its own, implementing [`ArcadeDriver`]; [`registry`] lists them all.
#![forbid(unsafe_code)]

pub use cab_board::*;
pub use cab_capcom::capcom;
pub use cab_classic::classic;
pub use cab_classic_ext::classic_ext;
pub use cab_cps1::cps1;
pub use cab_dataeast::dataeast;
pub use cab_golden::golden;
pub use cab_igs::igs;
pub use cab_irem_seibu::irem_seibu;
pub use cab_konami::konami;
pub use cab_mid90s::mid90s;
pub use cab_namco_snk::namco_snk;
pub use cab_neogeo::neogeo;
pub use cab_sega16::sega16;
pub use cab_shmup16::shmup16;
pub use cab_taito::taito;

pub mod registry;
