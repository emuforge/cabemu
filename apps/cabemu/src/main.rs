//! cabemu standalone entry point on desktop: all logic lives in `lib.rs`.
#![forbid(unsafe_code)]

#[cfg(not(target_os = "android"))]
fn main() -> std::process::ExitCode {
    cabemu::main()
}

/// Android starts the library (`android_main`), not a binary.
#[cfg(target_os = "android")]
fn main() {}
