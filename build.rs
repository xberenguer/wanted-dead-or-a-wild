use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command.status().expect("could not run crypto toolchain");
    assert!(status.success(), "crypto toolchain failed: {command:?}");
}

fn main() {
    // The esp Xtensa toolchain exposes fp; host rustc does not list it.
    // Declare the valid target capability without enabling it or hiding others.
    println!("cargo:rustc-check-cfg=cfg(target_feature, values(\"fp\"))");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=WANTED_RNG_CC");
    println!("cargo:rerun-if-env-changed=WANTED_RNG_AR");
    if env::var_os("CARGO_FEATURE_CRYPTO_OUTCOMES").is_none() {
        return;
    }
    let target = env::var("TARGET").unwrap();
    let host = env::var("HOST").unwrap();
    let compiler = env::var_os("WANTED_RNG_CC").unwrap_or_else(|| {
        assert_eq!(target, host, "set WANTED_RNG_CC for the target C compiler");
        "cc".into()
    });
    let archiver = env::var_os("WANTED_RNG_AR").unwrap_or_else(|| {
        assert_eq!(target, host, "set WANTED_RNG_AR for the target archiver");
        "ar".into()
    });
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=third_party/wanted_crypto");
    println!("cargo:rerun-if-changed=native/crypto_bridge.c");
    let mut objects = Vec::new();
    for (i, relative) in [
        "third_party/wanted_crypto/library/aes.c",
        "third_party/wanted_crypto/library/ctr_drbg.c",
        "third_party/wanted_crypto/library/platform_util.c",
        "native/crypto_bridge.c",
    ]
    .iter()
    .enumerate()
    {
        let object = output.join(format!("wanted_rng_{i}.o"));
        let mut command = Command::new(&compiler);
        command.args([
            "-std=c11",
            "-O2",
            "-ffunction-sections",
            "-fdata-sections",
            "-Wall",
            "-Wextra",
            "-Werror",
        ]);
        if target.starts_with("xtensa-") {
            command.args(["-mlongcalls", "-mtext-section-literals"]);
        }
        if env::var_os("CARGO_FEATURE_RNG_SELF_TEST").is_some() {
            command.arg("-DWANTED_RNG_SELF_TEST");
            command.arg("-Dprintf=wanted_rng_selftest_printf");
        }
        command.arg("-I").arg(root.join("third_party"));
        command
            .arg("-I")
            .arg(root.join("third_party/wanted_crypto"));
        command
            .arg("-c")
            .arg(root.join(relative))
            .arg("-o")
            .arg(&object);
        run(&mut command);
        objects.push(object);
    }
    let archive = output.join("libwanted_rng.a");
    // An existing archive may contain members from an earlier source list.
    if archive.exists() {
        fs::remove_file(&archive).unwrap();
    }
    run(Command::new(&archiver)
        .arg("crs")
        .arg(&archive)
        .args(objects));
    println!("cargo:rustc-link-search=native={}", output.display());
    println!("cargo:rustc-link-lib=static=wanted_rng");
}
