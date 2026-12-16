#!/bin/sh

function generate_lib {
  cargo run --bin cosplay-scanner -- -x "$1/input/protocol.xml" -c "$1/input/config.toml" > "$1/src/lib.rs"
}

generate_lib 'crates/protocols/xdg-shell'
generate_lib 'crates/protocols/wayland'
