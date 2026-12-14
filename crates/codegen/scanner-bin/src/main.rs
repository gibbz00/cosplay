//! # `cosplay-scanner-bin`

use std::{io::Write, path::PathBuf};

use clap::Parser;

/// Utility for converting Wayland XML protocol specifications into
/// `cosplay-codec` Rust source code. Output is passed to standard out.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long)]
    xml: PathBuf,
    #[arg(short, long)]
    config: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let rust_string = cosplay_scanner::run(args.xml, args.config)?;

    std::io::stdout()
        .write_all(rust_string.as_bytes())
        .map_err(|err| format!("Failed to write generated code to stdout: {err}"))?;

    Ok(())
}
