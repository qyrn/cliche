#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
packaged="$(sed -n 's/^pkgver=//p' packaging/PKGBUILD)"
if [ "$version" != "$packaged" ]; then
  echo "Cargo.toml says $version but packaging/PKGBUILD says $packaged" >&2
  exit 1
fi
sh scripts/build-native.sh
cargo build --release --workspace
mkdir -p dist
cd packaging
PKGDEST="$PWD/../dist" BUILDDIR="$PWD/../target/makepkg" makepkg --force --nodeps
