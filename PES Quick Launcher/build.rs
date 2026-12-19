use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=resources.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=icon.ico");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let out_obj = out_dir.join("resources.o");
        let status = Command::new("windres")
            .args(["-O", "coff", "resources.rc", "-o"])
            .arg(&out_obj)
            .status()
            .expect("Failed to execute windres");
        assert!(status.success(), "windres failed");
        println!("cargo:rustc-link-arg={}", out_obj.display());
    } else {
        let out_res = out_dir.join("resources.res");
        let status = Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&out_res)
            .arg("resources.rc")
            .status()
            .expect("Failed to execute rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg={}", out_res.display());
    }
}