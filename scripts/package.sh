#!/bin/sh
# Builds the release .so and puts the folder to copy into PengVIn's mods folder in dist/.
set -eu
cd "$(dirname "$0")/.."
cargo test --release
cargo build --release
out=dist/VarIableWeather
mkdir -p "$out"
cp target/release/libVarIableWeather.so mod.toml VarIableWeather.ini README.md "$out"
cp LICENSE "$out/LICENSE.txt"
sha256sum "$out/libVarIableWeather.so"
