#!/bin/sh

set -e

generate_lib() {
  _dir_prefix="crates/protocols/$1"
  cargo run --bin cosplay-scanner -- -x "$_dir_prefix/input/protocol.xml" -c "$_dir_prefix/input/config.toml" > "$_dir_prefix/src/lib.rs"
}

for protocol in $(ls crates/protocols);
do
    generate_lib $protocol
done
