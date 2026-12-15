//! cabemu as a dual-export core library: `forge-libretro` (`retro_*`) and `forge-c` v0.2 (`emuforge_*`).

use std::path::Path;

use forge_c::{Assets, Identity};

fn identify(path: &Path) -> Result<Identity, String> {
    let (_desc, info) = cabemu_core::identify_file(path)?;
    Ok(Identity {
        id: info.id,
        label: Some(info.description),
        serial: Some(info.shortname),
        ..Identity::default()
    })
}

const ASSETS: Assets = Assets {
    system_id: "arcade",
    system_name: "Arcade",
    controller_svg: Some(include_str!("../../../assets/controller/cabemu-controller.svg")),
    controller_layout: Some(include_str!("../../../assets/controller/cabemu-layout.toml")),
    icon_png: Some(include_bytes!("../../../packaging/linux/cabemu.png")),
    license: "GPL-3.0-or-later",
    repository: "emuforge/cabemu",
    identify: Some(identify),
};

forge_libretro::export!(cabemu::CORE);
forge_c::export!(cabemu::CORE, ASSETS);
