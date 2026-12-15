# Releasing

What the repository's workflows build, and where releases are published. Keep
this page aligned with `.github/workflows/ci.yml` and
`.github/workflows/report.yml`.

## Pre-releases and stable releases

A push to `main` runs `ci.yml`, which calls `emuforge/forge`'s shared
`emulator.yml` workflow (and `emulator-release.yml` once release packaging is
enabled). When every job passes, CI publishes a GitHub pre-release named by the
7-character commit SHA (`cabemu-<commit>-...`). Pushing a version tag (such as
`0.1.0`) through `./harness release cabemu <version> --yes` publishes a stable
release with clean filenames (`cabemu-<platform>...`) and build provenance
attestations (`gh attestation verify`).

Update [Releases](releases.md) with a `## <version>` section on `main` before
cutting any version tag.

## Published artifacts

Release packaging will be enabled in `.github/workflows/ci.yml` before launch,
publishing Linux (glibc and musl), macOS, Windows, mobile, dual-export
libretro / `forge-c` v0.2 libraries, WebAssembly (`cabemu_wasm.wasm`),
`SHA256SUMS`, and `ci-report.json`.

## Local release builds

Once the five applications in `apps/` are built, local release packages can be
reproduced using the sibling `../forge/release/build-*.sh` and `check-*.sh`
scripts (for example `../forge/release/build-wasm.sh .`).

## Workflows

| Workflow | Runs on | Does |
|---|---|---|
| `ci.yml` | pull requests, pushes to `main`, version tags | calls `emuforge/forge`'s `emulator.yml` (and `emulator-release.yml` once enabled) |
| `report.yml` | completion of `ci.yml` | calls `emuforge/forge`'s `build-report.yml` to attach `ci-report.json`, notify Discord, and refresh hub and site |
