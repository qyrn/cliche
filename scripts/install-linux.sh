#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

PREFIX="$HOME/.local"
DATA_DIR="${XDG_DATA_HOME:-$PREFIX/share}"

sh scripts/build-native.sh
cargo build --release --workspace

if pgrep -x cliche >/dev/null; then
  pkill -TERM -x cliche
  while pgrep -x cliche >/dev/null; do sleep 0.2; done
fi

for binary in cliche cliche-overlay cliche-history cliche-indicator; do
  install -Dm755 "target/release/$binary" "$PREFIX/bin/$binary"
done
for helper in kwin-grab kwin-windows kwin-record; do
  install -Dm755 "resources/bin/$helper" "$PREFIX/share/cliche/bin/$helper"
done
install -Dm644 -t "$PREFIX/share/cliche/tray" resources/tray/*.png
install -Dm644 resources/icon.png "$PREFIX/share/cliche/icon.png"
install -Dm644 resources/icon.png "$DATA_DIR/icons/hicolor/512x512/apps/cliche.png"
mkdir -p "$DATA_DIR/applications"
sed "s|^Exec=cliche|Exec=\"$PREFIX/bin/cliche\"|" packaging/cliche.desktop > "$DATA_DIR/applications/cliche.desktop"

nohup "$PREFIX/bin/cliche" --hidden >/dev/null 2>&1 &
echo "cliché installé dans $PREFIX/bin"
