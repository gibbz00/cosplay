//! # `cosplay-scanner`

use std::{io::Write, path::PathBuf};

use anyhow::Context;
use clap::Parser;

/// CLI utility for converting Wayland XML protocol specifications into
/// `cosplay-codec` Rust source code. Output is passed to standard out.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long)]
    xml: PathBuf,
    #[arg(short, long)]
    config: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let protocol = {
        let xml_path = args.xml.as_path();
        let xml = std::fs::read_to_string(xml_path).context(format!("Unable to read XML at {}.", xml_path.display()))?;
        cosplay_xml::Protocol::from_xml(&xml).context("Failed to deserialize XML.")?
    };

    let config = match args.config.as_ref() {
        Some(path) => {
            let config_str = std::fs::read_to_string(path).context(format!("Unable to read config at {}.", path.display()))?;
            toml::from_str(&config_str).context("Failed to deserialize config.")?
        }
        None => Default::default(),
    };

    let rust_string = cosplay_generator::Generator::run(protocol, config);

    std::io::stdout()
        .write_all(rust_string.as_bytes())
        .context("Failed to write generated code to stdout")?;

    Ok(())
}
