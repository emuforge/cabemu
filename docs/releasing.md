# Releasing

What the repository's workflows build, and where releases are published. Keep
this page aligned with `.github/workflows/ci.yml` and
`.github/workflows/report.yml`.

## Pre-releases and stable releases

A push to `main` runs `ci.yml`, which calls `emuforge/forge`'s shared
`emulator.yml` workflow (and `emulator-release.yml` once release packaging is
uncommented before launch). When every job passes, CI publishes a GitHub
pre-release named by the 7-character commit SHA (`cabemu-<commit>-...`). Pushing
a version tag (such as `0.1.0`) through `./harness release cabemu <version> --yes`
publishes a stable release with clean filenames (`cabemu-<platform>...`) and
build provenance attestations (`gh attestation verify`).

Update [Releases](releases.md) with a `## <version>` section on `main` before
cutting any version tag.

## Published artifacts

| Platform / Target | Artifact | Packaging mode |
|---|---|---|
| Linux (x86-64 / arm64, glibc / musl) | `cabemu` binary + `libcabemu_libretro.so` | Standalone + dual-export libretro / `forge-c` v0.2 |
| macOS (universal) | `cabemu.app` + `libcabemu_libretro.dylib` | Standalone + dual-export libretro / `forge-c` v0.2 |
| Windows (x86-64) | `cabemu.exe` + `cabemu_libretro.dll` | Standalone + dual-export libretro / `forge-c` v0.2 |
| WebAssembly | `cabemu_wasm.wasm` | Zero-import `wasm32-unknown-unknown` core |
| Integrity & telemetry | `SHA256SUMS`, `ci-report.json` | Build verification and hub/site refresh |

## Local release builds

Local packages and core exports can be built and verified using the sibling
`../forge/release/` scripts:

```text
../forge/release/build-wasm.sh .
cargo build --release -p cabemu-libretro
cargo run --manifest-path ../forge/Cargo.toml --bin forge-libretro-check -- target/release/libcabemu_libretro.so path/to/game.zip --frames 60
```

## Workflows

| Workflow | Runs on | Does |
|---|---|---|
| `ci.yml` | pull requests, pushes to `main`, version tags | calls `emuforge/forge`'s `emulator.yml` (and `emulator-release.yml` once enabled) |
| `report.yml` | completion of `ci.yml` | calls `emuforge/forge`'s `build-report.yml` to attach `ci-report.json`, notify Discord, and refresh hub and site |
