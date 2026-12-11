//! Optional build script for `experimental-libavcodec-static` feature.
//!
//! When the feature is OFF (default), this script does nothing and keeps iDock's MIT
//! default build 100% free of C/FFmpeg build dependencies.
//!
//! When `--features experimental-libavcodec-static` is enabled (internal testing / single-EXE
//! investigation), set `IDOCK_LIBAVCODEC_STATIC_DIR` to the prefix containing:
//!   - `include/libavcodec/avcodec.h`
//!   - `lib/libavcodec.a`
//!   - `lib/libavutil.a`

fn main() {
    println!("cargo:rerun-if-env-changed=IDOCK_LIBAVCODEC_STATIC_DIR");
    println!("cargo:rerun-if-changed=c/idock_eld_shim.c");

    #[cfg(feature = "experimental-libavcodec-static")]
    {
        use std::path::PathBuf;
        use std::process::Command;

        let prefix = std::env::var("IDOCK_LIBAVCODEC_STATIC_DIR").unwrap_or_else(|_| {
            panic!(
                "Feature `experimental-libavcodec-static` requires IDOCK_LIBAVCODEC_STATIC_DIR \
                 pointing to the minimal LGPL FFmpeg prefix containing include/ and lib/libavcodec.a"
            );
        });
        let prefix = PathBuf::from(prefix);
        let inc_dir = prefix.join("include");
        let lib_dir = prefix.join("lib");
        assert!(
            lib_dir.join("libavcodec.a").is_file() && lib_dir.join("libavutil.a").is_file(),
            "Expected libavcodec.a and libavutil.a inside {}",
            lib_dir.display()
        );

        let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
        let obj_path = out_dir.join("idock_eld_shim.o");
        let lib_path = out_dir.join("libidock_eld_shim.a");

        let status = Command::new("gcc")
            .args([
                "-O2",
                "-c",
                "c/idock_eld_shim.c",
                "-I",
                inc_dir.to_str().expect("utf8 include path"),
                "-o",
                obj_path.to_str().expect("utf8 obj path"),
            ])
            .status()
            .expect("failed to execute gcc for idock_eld_shim.c");
        assert!(status.success(), "gcc failed compiling c/idock_eld_shim.c");

        let ar_status = Command::new("ar")
            .args([
                "rcs",
                lib_path.to_str().expect("utf8 lib path"),
                obj_path.to_str().expect("utf8 obj path"),
            ])
            .status()
            .expect("failed to execute ar for libidock_eld_shim.a");
        assert!(
            ar_status.success(),
            "ar failed creating libidock_eld_shim.a"
        );

        println!("cargo:rustc-link-search=native={}", out_dir.display());
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        println!("cargo:rustc-link-lib=static=idock_eld_shim");
        println!("cargo:rustc-link-lib=static=avcodec");
        println!("cargo:rustc-link-lib=static=avutil");
        // FFmpeg minimal static libavutil uses Win32 bcrypt (random) & standard CRT/math
        println!("cargo:rustc-link-lib=bcrypt");
    }
}
