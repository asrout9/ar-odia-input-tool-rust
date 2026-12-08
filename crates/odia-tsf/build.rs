use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let resources_dir = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("resources");
    let rc_file = resources_dir.join("tsf.rc");

    println!("cargo:rerun-if-changed={}", rc_file.display());
    println!(
        "cargo:rerun-if-changed={}",
        resources_dir.join("app.ico").display()
    );

    if !rc_file.exists() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    if target_env == "gnu" {
        let format = if target_arch == "x86" {
            "pe-i386"
        } else {
            "pe-x86-64"
        };
        let res_obj = out_dir.join("tsf_res.o");
        let bundled_windres = manifest_dir
            .join("..")
            .join("..")
            .join("..")
            .join("tools")
            .join("w64devkit")
            .join("bin")
            .join("windres.exe");
        let windres_bin = if bundled_windres.exists() {
            bundled_windres
        } else {
            PathBuf::from("windres")
        };
        let status = Command::new(windres_bin)
            .arg("-F")
            .arg(format)
            .arg("-I")
            .arg(&resources_dir)
            .arg(&rc_file)
            .arg("-o")
            .arg(&res_obj)
            .status();

        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg={}", res_obj.display());
            }
        }
    }
}

