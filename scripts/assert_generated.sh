#!/bin/sh

set -e

_temp_dir=/tmp/.cosplay_compare
mkdir -p $_temp_dir

assert_updated() {
  _dir_prefix="crates/protocols/$1"

  _name_1="$_dir_prefix/src/lib.rs"
  _name_2="/tmp/$1.rs"

  mv $_name_1 $_name_2

  cargo run --bin cosplay-scanner -- -x "$_dir_prefix/input/protocol.xml" -c "$_dir_prefix/input/config.toml" > $_name_1

  cmp $_name_1 $_name_2
}

for protocol in $(ls crates/protocols);
do
    assert_updated $protocol
done
