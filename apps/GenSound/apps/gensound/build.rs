//! Windows only: embed the app icon and version info (VERSIONINFO) into `gensound.exe`, so it
//! shows in Explorer, the taskbar, the Start menu and Alt-Tab.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `GENSOUND_REQUIRE_WINRES=1` turns it
//! into an error (for release builds).
//!
//! `GENSOUND_BUILD_CHANNEL=nightly-v1` compiles the isolated Nightly flavor: `cfg(gensound_nightly_v1)`,
//! the Nightly icon, `ProductName "GenSound Nightly"` and the exact feed version as
//! `ProductVersion` (the Launcher checks that field, not FileVersion). An unset, empty or `stable`
//! channel is the stable build; anything else is a build error.

#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=GENSOUND_BUILD_CHANNEL");
    println!("cargo:rustc-check-cfg=cfg(gensound_nightly_v1)");
    let nightly = match std::env::var("GENSOUND_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=gensound_nightly_v1");
            true
        }
        // An empty value (an unset CI input) means the default stable build.
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported GENSOUND_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    println!("cargo:rerun-if-changed=../../assets/app-icon/gensound.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/gensound-nightly.ico");
    println!("cargo:rerun-if-env-changed=GENSOUND_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=GENSOUND_VERSION");
    println!("cargo:rerun-if-env-changed=GENSOUND_OVERRIDE_VERSION");
    let built_version = if nightly {
        // The feed identity is GENSOUND_VERSION. The packaging scripts (packaging/env.sh and the
        // Linux package.sh, inherited from GenPhoto) set the same value as
        // GENSOUND_OVERRIDE_VERSION, which is accepted as the one alias so both agree.
        let identity = std::env::var("GENSOUND_VERSION").or_else(|_| std::env::var("GENSOUND_OVERRIDE_VERSION"));
        match identity {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit GENSOUND_VERSION feed identity (GENSOUND_OVERRIDE_VERSION is accepted)");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=GENSOUND_BUILT_VERSION={built_version}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "GenSound Nightly" } else { "GenSound" })
        .set("FileDescription", if nightly { "GenSound Nightly digital audio workstation" } else { "GenSound digital audio workstation" })
        .set("CompanyName", "Learning Machines LLC")
        .set("LegalCopyright", "Copyright (c) the SoundCraft authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "gensound.exe")
        .set("InternalName", "gensound");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("GENSOUND_REQUIRE_WINRES").is_some() {
            // The workspace denies `clippy::panic`, build scripts included: stop the build with
            // the reason on stderr.
            eprintln!("embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=gensound.exe built without icon/version resources: {e}");
    }
}
