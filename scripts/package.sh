#!/bin/sh
# Builds the release .so and puts the folder to copy into PengVIn's mods folder in dist/.
set -eu
cd "$(dirname "$0")/.."
cargo test --release
cargo build --release
out=dist/VarIableWeather
mkdir -p "$out"
cp target/release/libVarIableWeather.so VarIableWeather.ini README.md "$out"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
sed "s/^version = .*/version = \"$version\"/" mod.toml >"$out/mod.toml"
cp LICENSE "$out/LICENSE.txt"
sha256sum "$out/libVarIableWeather.so"
