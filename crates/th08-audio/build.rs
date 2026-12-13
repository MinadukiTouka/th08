//! Android: compile the miniaudio device shim (OpenSL ES on Android 5–7, AAudio on 8+ normally).
//!
//! The Rust side feeds the existing mixer through one callback; miniaudio owns the native device.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        let mut build = cc::Build::new();
        build
            .file("src/android/shim.c")
            .include("src/android")
            // API 21 NDK headers have no aaudio; OpenSL ES (API 16+) is the common path.
            .define("MA_NO_AAUDIO", None)
            .flag_if_supported("-std=c99")
            .warnings(false);
        build.compile("th08_miniaudio");
        println!("cargo:rerun-if-changed=src/android/shim.c");
        println!("cargo:rerun-if-changed=src/android/miniaudio.h");
    }
}
