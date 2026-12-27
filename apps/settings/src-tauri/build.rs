fn main() {
    tauri_build::build();

    // cargo check from another host type-checks the Rust interface only.
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        use std::{env, path::PathBuf, process::Command};
        println!("cargo:rerun-if-changed=macos/Host.m");
        println!("cargo:rerun-if-changed=macos/Widgets.h");
        println!("cargo:rerun-if-changed=macos/Previews.h");
        println!("cargo:rerun-if-changed=macos/Wallpaper.h");
        println!("cargo:rerun-if-changed=macos/Search.h");
        println!("cargo:rerun-if-changed=macos/DockPins.h");
        let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Host.o");
        let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
            "aarch64" => "arm64",
            "x86_64" => "x86_64",
            _ => panic!("unsupported Mac architecture"),
        };
        let status = Command::new("xcrun")
            .args([
                "clang",
                "-arch",
                arch,
                "-mmacosx-version-min=13.0",
                "-fobjc-arc",
                "-fmodules",
                "-Wall",
                "-c",
                "macos/Host.m",
                "-o",
            ])
            .arg(&object)
            .status()
            .expect("Xcode command line tools");
        assert!(status.success(), "AppKit host compilation failed");
        println!("cargo:rustc-link-arg={}", object.display());
        // rustc links with -nodefaultlibs. The @available check in DDPreviews
        // needs Clang's __isPlatformVersionAtLeast even when Rust uses LTO.
        // Match the compiler that produced Host.o and keep the archive after it.
        let resources = Command::new("xcrun")
            .args(["clang", "-print-resource-dir"])
            .output()
            .expect("query Clang resource directory");
        assert!(
            resources.status.success(),
            "xcrun could not locate Clang resources"
        );
        let resources = String::from_utf8(resources.stdout).expect("Clang resource path");
        let runtime = PathBuf::from(resources.trim()).join("lib/darwin/libclang_rt.osx.a");
        assert!(runtime.is_file(), "missing runtime: {}", runtime.display());
        println!("cargo:rustc-link-arg={}", runtime.display());

        // Host.o is linked by rustc, outside clang’s module auto-link step.
        println!("cargo:rustc-link-lib=objc");
        for framework in [
            "Foundation",
            "CoreFoundation",
            "AppKit",
            "QuartzCore",
            "ScreenCaptureKit",
            "AVFoundation",
            "AVFAudio",
            "ImageIO",
            "UniformTypeIdentifiers",
            "CoreGraphics",
            "Metal",
            "MetalKit",
            "ServiceManagement",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
