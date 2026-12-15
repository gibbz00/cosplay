#![allow(missing_docs)]

use std::{io::Write, path::Path};

const XML_DIR: &str = "xml";
const TOML_DIR: &str = "config";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={XML_DIR}");
    println!("cargo::rerun-if-changed={TOML_DIR}");

    let mut output_file = {
        let out_dir = std::env::var_os("OUT_DIR").unwrap();
        let dest_path = Path::new(&out_dir).join("combined.rs");
        std::fs::File::create(dest_path)?
    };

    for entry in std::fs::read_dir(XML_DIR)? {
        let xml_path = entry?.path();
        let xml_path = xml_path.as_path();

        let protocol = {
            let xml = std::fs::read_to_string(xml_path).map_err(|err| format!("Unable to read XML at {}: {err}", xml_path.display()))?;
            cosplay_xml::Protocol::from_xml(&xml).map_err(|err| format!("Failed to deserialize XML: {err}"))?
        };

        let config = {
            let name = xml_path
                .file_stem()
                .expect("Path has no file name.")
                .to_str()
                .expect("File name is valid unicode.");

            let toml_path = Path::new(TOML_DIR).join(format!("{name}.toml"));

            match toml_path.exists() {
                true => {
                    let path = toml_path.as_path();

                    let config_str =
                        std::fs::read_to_string(path).map_err(|err| format!("Unable to read config at {}: {err}", path.display()))?;

                    toml::from_str(&config_str).map_err(|err| format!("Failed to deserialize config: {}", err))?
                }
                false => Default::default(),
            }
        };

        let rust = cosplay_generator::Generator::run(protocol, config);

        output_file.write_all(rust.as_bytes())?;
    }

    Ok(())
}
