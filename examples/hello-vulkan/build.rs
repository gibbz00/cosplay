#![allow(missing_docs)]

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=shaders/clear.slang");

    let out_dir = std::env::var_os("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("clear.spv");

    let command_result = std::process::Command::new("slangc")
        .arg("shaders/clear.slang")
        .args(["-target", "spirv"])
        .args(["-profile", "spirv_1_5"])
        .args(["-entry", "main"])
        .args(["-stage", "compute"])
        .arg("-DRENDER_WIDTH=800")
        .arg("-DRENDER_HEIGHT=600")
        .arg("-o")
        .arg(dest_path)
        .output()?;

    if !command_result.status.success() {
        let err = String::from_utf8(command_result.stderr).expect("Invalid utf-8 from stdout.");
        panic!("{err}");
    }

    Ok(())
}
