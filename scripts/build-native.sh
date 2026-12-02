#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p resources/bin
for helper in kwin-grab kwin-windows; do
  cc -O2 -Wall -Wextra -Werror -o "resources/bin/$helper" "native/$helper.c" $(pkg-config --cflags --libs libsystemd) -pthread
done

generated="$(mktemp -d)"
trap 'rm -rf "$generated"' EXIT
protocol=native/protocols/zkde-screencast-unstable-v1.xml
wayland-scanner client-header "$protocol" "$generated/zkde-screencast-unstable-v1-client-protocol.h"
wayland-scanner private-code "$protocol" "$generated/zkde-screencast-unstable-v1-protocol.c"
cc -O2 -Wall -Wextra -Werror -I"$generated" -o resources/bin/kwin-record native/kwin-record.c \
  "$generated/zkde-screencast-unstable-v1-protocol.c" $(pkg-config --cflags --libs wayland-client) -lm
